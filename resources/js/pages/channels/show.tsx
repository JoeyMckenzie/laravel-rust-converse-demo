import { Avatar } from '@astryxdesign/core/Avatar';
import { ChatLayout, ChatMessage, ChatMessageBubble, ChatMessageList } from '@astryxdesign/core/Chat';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Heading } from '@astryxdesign/core/Heading';
import { Text } from '@astryxdesign/core/Text';
import { usePage } from '@inertiajs/react';

import { MessageAttachments } from '@/components/message-attachments';
import { MessageComposer } from '@/components/message-composer';
import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { Channel, Message, Workspace } from '@/types/models';

interface Props {
    workspace: Workspace;
    channels: Channel[];
    channel: Channel;
    messages: Message[];
}

const time = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

const Show = ({ workspace, channels, channel, messages }: Props) => {
    const me = usePage().props.auth.user?.id;

    return (
        <WorkspaceLayout
            title={`#${channel.name}`}
            workspace={workspace}
            channels={channels}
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
                        action={`/workspaces/${workspace.slug}/channels/${channel.id}/messages`}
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
                    <ChatMessageList>
                        {messages.map((message) => (
                            <ChatMessage
                                key={message.id}
                                sender={message.user_id === me ? 'user' : 'assistant'}
                                avatar={<Avatar name={message.user.name} size="sm" />}
                            >
                                {message.body !== '' && (
                                    <ChatMessageBubble
                                        name={message.user.name}
                                        metadata={time.format(new Date(message.created_at))}
                                    >
                                        {message.body}
                                    </ChatMessageBubble>
                                )}
                                {message.attachments.length > 0 && (
                                    <ChatMessageBubble
                                        variant="ghost"
                                        name={message.body === '' ? message.user.name : undefined}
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
