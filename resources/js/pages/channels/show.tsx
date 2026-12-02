import { EmptyState } from '@astryxdesign/core/EmptyState';
import { Heading } from '@astryxdesign/core/Heading';
import { Text } from '@astryxdesign/core/Text';

import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { Channel, Workspace } from '@/types/models';

interface Props {
    workspace: Workspace;
    channels: Channel[];
    channel: Channel;
}

const Show = ({ workspace, channels, channel }: Props) => {
    return (
        <WorkspaceLayout
            title={`#${channel.name}`}
            workspace={workspace}
            channels={channels}
            activeChannelId={channel.id}
            header={
                <>
                    <Heading level={1}># {channel.name}</Heading>
                    {channel.topic && <Text color="secondary">{channel.topic}</Text>}
                </>
            }
        >
            <EmptyState
                title={`This is the start of #${channel.name}.`}
                description="Messages arrive in the next phase."
            />
        </WorkspaceLayout>
    );
};

export default Show;
