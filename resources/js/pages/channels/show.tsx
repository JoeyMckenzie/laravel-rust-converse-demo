import { Avatar } from '@astryxdesign/core/Avatar';
import { ChatLayout, ChatMessage, ChatMessageBubble, ChatMessageList } from '@astryxdesign/core/Chat';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Heading } from '@astryxdesign/core/Heading';
import { Text } from '@astryxdesign/core/Text';
import { spacingVars } from '@astryxdesign/core/theme/tokens.stylex';
import { usePage } from '@inertiajs/react';
import * as stylex from '@stylexjs/stylex';
import type { ReactNode } from 'react';

import { MessageAttachments } from '@/components/message-attachments';
import { MessageComposer } from '@/components/message-composer';
import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { Channel, Message, UnreadCounts, Workspace } from '@/types/models';
import { workspaces } from '@/routes';

interface Props {
    workspace: Workspace;
    channels: Channel[];
    unread: UnreadCounts;
    channel: Channel;
    messages: Message[];
}

const time = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

const styles = stylex.create({
    name: { display: 'block', paddingBlockEnd: spacingVars['--spacing-3'] },
    sentAt: { display: 'block', paddingBlockStart: spacingVars['--spacing-2'] },
});

// The bubble's name and metadata slots sit flush against it; a little air keeps them readable.
const SenderName = ({ children }: { children: ReactNode }) => {
    return <span {...stylex.props(styles.name)}>{children}</span>;
};

const SentAt = ({ at }: { at: string }) => {
    return (
        <span {...stylex.props(styles.sentAt)}>
            <Text type="supporting">{time.format(new Date(at))}</Text>
        </span>
    );
};

const Show = ({ workspace, channels, channel, messages, unread }: Props) => {
    const me = usePage().props.auth.user?.id;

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
            <ChatLayout
                composer={
                    <MessageComposer
                        action={workspaces.channels.messages.store({ workspace: workspace.slug, channel: channel.id })}
                        channelName={channel.name}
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
                    <ChatMessageList density="balanced">
                        {messages.map((message) => (
                            <ChatMessage
                                key={message.id}
                                sender={message.user_id === me ? 'user' : 'assistant'}
                                avatar={<Avatar name={message.user.name} size="sm" />}
                            >
                                {message.body !== '' && (
                                    <ChatMessageBubble
                                        name={<SenderName>{message.user.name}</SenderName>}
                                        metadata={<SentAt at={message.created_at} />}
                                    >
                                        {message.body}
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
                            </ChatMessage>
                        ))}
                    </ChatMessageList>
                )}
            </ChatLayout>
        </WorkspaceLayout>
    );
};

export default Show;
