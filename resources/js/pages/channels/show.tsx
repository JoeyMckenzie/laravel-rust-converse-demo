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
                    <h1 className="font-semibold text-zinc-900"># {channel.name}</h1>
                    {channel.topic && <p className="text-sm text-zinc-500">{channel.topic}</p>}
                </>
            }
        >
            <div className="flex h-full flex-col items-center justify-center text-center">
                <p className="text-lg font-medium text-zinc-900">This is the start of #{channel.name}.</p>
                <p className="mt-1 text-sm text-zinc-500">Messages arrive in the next phase.</p>
            </div>
        </WorkspaceLayout>
    );
};

export default Show;
