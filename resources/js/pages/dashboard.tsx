import { Link } from '@inertiajs/react';

import { AppLayout } from '@/layouts/app-layout';
import type { Workspace } from '@/types/models';

interface Props {
    workspaces: (Workspace & { members_count: number; channels_count: number })[];
}

const Dashboard = ({ workspaces }: Props) => {
    return (
        <AppLayout title="Your workspaces">
            <div className="flex max-w-2xl flex-col gap-4">
                {workspaces.length === 0 ? (
                    <div className="rounded-xl border border-dashed border-zinc-300 bg-white p-8 text-center">
                        <p className="font-medium text-zinc-900">You're not in any workspaces yet.</p>
                        <p className="mt-1 text-sm text-zinc-500">
                            Create one, or ask a workspace owner to add you by email.
                        </p>
                    </div>
                ) : (
                    <ul className="divide-y divide-zinc-200 rounded-xl border border-zinc-200 bg-white shadow-sm">
                        {workspaces.map((workspace) => (
                            <li key={workspace.id}>
                                <Link
                                    href={`/workspaces/${workspace.slug}`}
                                    className="flex items-center justify-between px-5 py-4 hover:bg-zinc-50"
                                >
                                    <span className="font-medium text-zinc-900">{workspace.name}</span>
                                    <span className="text-sm text-zinc-500">
                                        {workspace.channels_count} channels · {workspace.members_count} members
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
                <Link
                    href="/workspaces/create"
                    className="self-start rounded-md bg-indigo-600 px-4 py-2 text-sm font-semibold text-white hover:bg-indigo-500"
                >
                    Create a workspace
                </Link>
            </div>
        </AppLayout>
    );
};

export default Dashboard;
