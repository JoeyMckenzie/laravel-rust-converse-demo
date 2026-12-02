import { Button } from '@astryxdesign/core/Button';
import { Card } from '@astryxdesign/core/Card';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import { List, ListItem } from '@astryxdesign/core/List';

import { AppLayout } from '@/layouts/app-layout';
import type { Workspace } from '@/types/models';
import { workspaces as workspaceRoutes } from '@/routes';

interface Props {
    workspaces: (Workspace & { members_count: number; channels_count: number })[];
}

const Dashboard = ({ workspaces }: Props) => {
    const create = <Button variant="primary" label="Create a workspace" href={workspaceRoutes.create().url} />;

    if (workspaces.length === 0) {
        return (
            <AppLayout title="Your workspaces">
                <Card>
                    <EmptyState
                        title="You're not in any workspaces yet."
                        description="Create one, or ask a workspace owner to add you by email."
                        actions={create}
                    />
                </Card>
            </AppLayout>
        );
    }

    return (
        <AppLayout title="Your workspaces">
            <Card padding={0}>
                <List>
                    {workspaces.map((workspace) => (
                        <ListItem
                            key={workspace.id}
                            label={workspace.name}
                            description={`${workspace.channels_count} channels · ${workspace.members_count} members`}
                            href={workspaceRoutes.show({ workspace: workspace.slug }).url}
                        />
                    ))}
                </List>
            </Card>
            <div>{create}</div>
        </AppLayout>
    );
};

export default Dashboard;
