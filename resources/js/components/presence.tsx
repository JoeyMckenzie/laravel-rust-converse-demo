import { Avatar, AvatarStatusDot } from '@astryxdesign/core/Avatar';
import { Banner } from '@astryxdesign/core/Banner';
import { useConnectionStatus, useEchoPresence } from '@laravel/echo-react';
import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';

interface PresentMember {
    id: number;
    name: string;
}

const OnlineContext = createContext<ReadonlySet<number>>(new Set());

/** Joins the workspace's presence channel and tells everything inside who is online. */
const WorkspacePresence = ({ workspace, children }: { workspace: string; children: ReactNode }) => {
    const [online, setOnline] = useState<ReadonlySet<number>>(new Set());
    const { channel } = useEchoPresence(`workspaces.${workspace}`);

    useEffect(() => {
        channel()
            ?.here((members: PresentMember[]) => setOnline(new Set(members.map((member) => member.id))))
            .joining((member: PresentMember) => setOnline((current) => new Set(current).add(member.id)))
            .leaving((member: PresentMember) =>
                setOnline((current) => {
                    const next = new Set(current);
                    next.delete(member.id);
                    return next;
                }),
            );
    }, [channel]);

    return <OnlineContext value={online}>{children}</OnlineContext>;
};

/** A member's avatar, with a green dot while they have Converse open. */
const MemberAvatar = ({ user }: { user: { id: number; name: string } }) => {
    const isOnline = useContext(OnlineContext).has(user.id);

    return (
        <Avatar
            name={user.name}
            size="sm"
            tooltip={false}
            status={isOnline ? <AvatarStatusDot label="Online" /> : undefined}
        />
    );
};

/** Warns when the live connection drops; Echo keeps retrying on its own. */
const ConnectionBanner = () => {
    const status = useConnectionStatus();
    if (status === 'connected' || status === 'connecting') {
        return null;
    }

    return (
        <Banner
            status="warning"
            title={status === 'reconnecting' ? 'Reconnecting…' : 'Offline'}
            description="New messages will show up once the live connection is back."
        />
    );
};

export { ConnectionBanner, MemberAvatar, WorkspacePresence };
