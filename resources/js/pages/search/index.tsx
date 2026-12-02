import { Card } from '@astryxdesign/core/Card';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Heading } from '@astryxdesign/core/Heading';
import { List, ListItem } from '@astryxdesign/core/List';
import { Text } from '@astryxdesign/core/Text';
import { TextInput } from '@astryxdesign/core/TextInput';
import { VStack } from '@astryxdesign/core/VStack';
import { InfiniteScroll, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { MemberAvatar } from '@/components/presence';
import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { Channel, Message, ScrollPage, UnreadCounts, Workspace } from '@/types/models';
import { workspaces } from '@/routes';

interface Props {
    workspace: Workspace;
    channels: Channel[];
    unread: UnreadCounts;
    q: string;
    results?: ScrollPage<Message>;
}

const time = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

const Index = ({ workspace, channels, unread, q, results }: Props) => {
    const form = useForm({ q });
    const channelNames = new Map(channels.map((channel) => [channel.id, channel.name]));

    function submit(event: FormEvent) {
        event.preventDefault();
        form.get(workspaces.search.index({ workspace: workspace.slug }).url, { reset: ['results'] });
    }

    return (
        <WorkspaceLayout
            title={q ? `“${q}”` : 'Search'}
            workspace={workspace}
            channels={channels}
            unread={unread}
            header={<Heading level={1}>Search</Heading>}
        >
            <VStack gap={4} maxWidth={720}>
                <form onSubmit={submit} role="search">
                    <TextInput
                        label="Search messages"
                        isLabelHidden
                        type="search"
                        startIcon="search"
                        placeholder={`Search ${workspace.name}…`}
                        htmlName="q"
                        value={form.data.q}
                        onChange={(value) => form.setData('q', value)}
                    />
                </form>
                {results && results.data.length === 0 && (
                    <EmptyState title={`No messages match “${q}”.`} description="Try fewer or different words." />
                )}
                {results && results.data.length > 0 && (
                    <Card padding={0}>
                        <InfiniteScroll data="results" preserveUrl>
                            <List>
                                {results.data.map((message) => (
                                    <ListItem
                                        key={message.id}
                                        href={`${
                                            workspaces.channels.show({
                                                workspace: workspace.slug,
                                                channel: message.channel_id,
                                            }).url
                                        }?message=${message.id}`}
                                        startContent={<MemberAvatar user={message.user} />}
                                        label={`${message.user.name} in #${channelNames.get(message.channel_id) ?? ''}`}
                                        description={message.body}
                                        endContent={
                                            <Text type="supporting">{time.format(new Date(message.created_at))}</Text>
                                        }
                                    />
                                ))}
                            </List>
                        </InfiniteScroll>
                    </Card>
                )}
            </VStack>
        </WorkspaceLayout>
    );
};

export default Index;
