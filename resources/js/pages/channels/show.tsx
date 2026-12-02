import { Banner } from '@astryxdesign/core/Banner';
import { Button } from '@astryxdesign/core/Button';
import { ChatLayout, ChatMessage, ChatMessageBubble, ChatMessageList } from '@astryxdesign/core/Chat';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Heading } from '@astryxdesign/core/Heading';
import { HStack } from '@astryxdesign/core/HStack';
import { Text } from '@astryxdesign/core/Text';
import { colorVars, spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { InfiniteScroll, usePage } from '@inertiajs/react';
import { useEcho } from '@laravel/echo-react';
import * as stylex from '@stylexjs/stylex';
import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';

import { EditedLabel, MessageEditor, MessageMenu, MessageReactions } from '@/components/message-actions';
import { MessageAttachments } from '@/components/message-attachments';
import { MessageComposer } from '@/components/message-composer';
import { MemberAvatar } from '@/components/presence';
import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { SharedUser } from '@/types/global';
import type { Channel, Message, ScrollPage, UnreadCounts, Workspace } from '@/types/models';
import { workspaces } from '@/routes';

interface Props {
    workspace: Workspace;
    channels: Channel[];
    unread: UnreadCounts;
    channel: Channel;
    /** Newest first; the page shows them oldest first. */
    messages: ScrollPage<Message>;
    /** A message opened from search, to outline. The page opens with it near the bottom. */
    highlight: number | null;
    /** Whether the page starts at `highlight` in older history instead of at the newest message. */
    history: boolean;
}

const time = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

const styles = stylex.create({
    name: { display: 'block', paddingBlockEnd: spacingVars['--spacing-3'] },
    sentAt: { display: 'block', paddingBlockStart: spacingVars['--spacing-2'] },
    highlight: {
        outlineColor: colorVars['--color-accent'],
        outlineOffset: 2,
        outlineStyle: 'solid',
        outlineWidth: 2,
    },
});

// The bubble's name and metadata slots sit flush against it; a little air keeps them readable.
const SenderName = ({ children }: { children: ReactNode }) => {
    return <span {...stylex.props(styles.name)}>{children}</span>;
};

const SentAt = ({ at, edited }: { at: string; edited: boolean }) => {
    return (
        <span {...stylex.props(styles.sentAt)}>
            <Text type="supporting">{time.format(new Date(at))}</Text> {edited && <EditedLabel />}
        </span>
    );
};

interface Typist {
    id: number;
    name: string;
}

const TYPING_TIMEOUT = 3000;
const TYPING_RESEND = 2000;

/**
 * Follows a channel live: messages others post arrive over Echo, and composers whisper "typing"
 * to everyone else on the channel without a round trip to the server.
 */
const useLiveChannel = (channel: Channel, me: SharedUser | null) => {
    const [incoming, setIncoming] = useState<Message[]>([]);
    const [typists, setTypists] = useState<Typist[]>([]);
    // Edits, reactions, and deletes since the page loaded, by message ID; `null` means deleted...
    const [changes, setChanges] = useState<ReadonlyMap<number, Message | null>>(new Map());
    const timers = useRef(new Map<number, number>());
    const lastWhisper = useRef(0);

    const stopTyping = useCallback((id: number) => {
        window.clearTimeout(timers.current.get(id));
        timers.current.delete(id);
        setTypists((current) => current.filter((typist) => typist.id !== id));
    }, []);

    const { channel: subscription } = useEcho<{ message: Message }>(
        `channels.${channel.id}`,
        'MessageCreated',
        ({ message }) => {
            setIncoming((current) => [...current, message]);
            stopTyping(message.user_id);
        },
        [channel.id],
    );

    const change = useCallback((id: number, message: Message | null) => {
        setChanges((current) => new Map(current).set(id, message));
    }, []);

    useEcho<{ message: Message }>(
        `channels.${channel.id}`,
        'MessageUpdated',
        ({ message }) => change(message.id, message),
        [channel.id, change],
    );

    useEcho<{ message_id: number }>(
        `channels.${channel.id}`,
        'MessageDeleted',
        ({ message_id }) => change(message_id, null),
        [channel.id, change],
    );

    useEffect(() => {
        const live = subscription();
        const typing = (typist: Typist) => {
            window.clearTimeout(timers.current.get(typist.id));
            timers.current.set(
                typist.id,
                window.setTimeout(() => stopTyping(typist.id), TYPING_TIMEOUT),
            );
            setTypists((current) => (current.some((other) => other.id === typist.id) ? current : [...current, typist]));
        };
        live?.listenForWhisper('typing', typing);

        return () => {
            live?.stopListeningForWhisper('typing', typing);
        };
    }, [subscription, stopTyping]);

    const announceTyping = () => {
        if (!me || Date.now() - lastWhisper.current < TYPING_RESEND) {
            return;
        }

        lastWhisper.current = Date.now();
        subscription()?.whisper('typing', { id: me.id, name: me.name } satisfies Typist);
    };

    return { incoming, changes, change, typists, announceTyping };
};

function typingText(typists: Typist[]) {
    if (typists.length === 0) {
        return null;
    }

    if (typists.length === 1) {
        return `${typists[0].name} is typing…`;
    }

    if (typists.length === 2) {
        return `${typists[0].name} and ${typists[1].name} are typing…`;
    }

    return 'Several people are typing…';
}

const Show = ({ workspace, channels, channel, messages: pages, unread, highlight, history }: Props) => {
    const user = usePage().props.auth.user;
    const me = user?.id;
    const { incoming, changes, change, typists, announceTyping } = useLiveChannel(channel, user);
    const [editing, setEditing] = useState<number | null>(null);
    const canModerate = workspace.owner_id === me;
    const loaded = pages.data.toReversed();
    const newest = loaded.at(-1)?.id ?? 0;
    // In older history, newer messages aren't loaded yet, so live ones would leave a gap...
    const live = history ? [] : incoming.filter((message) => message.channel_id === channel.id && message.id > newest);
    const messages = [...loaded, ...live].flatMap((message) => {
        const changed = changes.get(message.id);
        if (changed === undefined) {
            return [message];
        }

        return changed === null ? [] : [changed];
    });
    const onChanged = (message: Message) => change(message.id, message);
    const activity = typingText(typists);
    const params = { workspace: workspace.slug, channel: channel.id };

    return (
        <WorkspaceLayout
            title={`#${channel.name}`}
            workspace={workspace}
            channels={channels}
            unread={unread}
            activeChannelId={channel.id}
            fill
            header={
                <>
                    <Heading level={1}># {channel.name}</Heading>
                    {channel.topic && <Text color="secondary">{channel.topic}</Text>}
                </>
            }
        >
            {history && (
                <Banner
                    status="info"
                    title="You're viewing older messages."
                    endContent={
                        <Button
                            variant="secondary"
                            size="sm"
                            label="Jump to latest"
                            href={workspaces.channels.show(params).url}
                        />
                    }
                />
            )}
            <ChatLayout
                composer={
                    <MessageComposer
                        action={workspaces.channels.messages.store(params)}
                        channelName={channel.name}
                        onType={announceTyping}
                        activity={activity && <Text type="supporting">{activity}</Text>}
                    />
                }
                emptyState={
                    <EmptyState
                        title={`This is the start of #${channel.name}.`}
                        description="Say hello, or drop in a file."
                    />
                }
            >
                {messages.length > 0 && (
                    <InfiniteScroll data="messages" reverse preserveUrl autoScroll={!history}>
                        <ChatMessageList density="balanced">
                            {messages.map((message) => (
                                <ChatMessage
                                    key={message.id}
                                    sender={message.user_id === me ? 'user' : 'assistant'}
                                    avatar={<MemberAvatar user={message.user} />}
                                >
                                    {(message.body !== '' || editing === message.id) && (
                                        <ChatMessageBubble
                                            xstyle={message.id === highlight && styles.highlight}
                                            name={<SenderName>{message.user.name}</SenderName>}
                                            metadata={
                                                <SentAt at={message.created_at} edited={message.edited_at !== null} />
                                            }
                                        >
                                            {editing === message.id ? (
                                                <MessageEditor
                                                    workspace={workspace.slug}
                                                    message={message}
                                                    onChanged={onChanged}
                                                    onDone={() => setEditing(null)}
                                                />
                                            ) : (
                                                message.body
                                            )}
                                        </ChatMessageBubble>
                                    )}
                                    {message.attachments.length > 0 && (
                                        <ChatMessageBubble
                                            variant="ghost"
                                            name={
                                                message.body === '' ? (
                                                    <SenderName>{message.user.name}</SenderName>
                                                ) : undefined
                                            }
                                        >
                                            <MessageAttachments attachments={message.attachments} />
                                        </ChatMessageBubble>
                                    )}
                                    <ChatMessageBubble variant="ghost">
                                        <HStack gap={1} align="center">
                                            <MessageReactions
                                                workspace={workspace.slug}
                                                message={message}
                                                onChanged={onChanged}
                                                me={me}
                                            />
                                            <MessageMenu
                                                workspace={workspace.slug}
                                                message={message}
                                                canEdit={message.user_id === me && message.body !== ''}
                                                canDelete={message.user_id === me || canModerate}
                                                onEdit={() => setEditing(message.id)}
                                                onDeleted={(id) => change(id, null)}
                                            />
                                        </HStack>
                                    </ChatMessageBubble>
                                </ChatMessage>
                            ))}
                        </ChatMessageList>
                    </InfiniteScroll>
                )}
            </ChatLayout>
        </WorkspaceLayout>
    );
};

export default Show;
