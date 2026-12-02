import { usePage } from '@inertiajs/react';

import { AppLayout } from '@/layouts/app-layout';

const Dashboard = () => {
    const { auth } = usePage().props;

    return (
        <AppLayout title="Dashboard">
            <div className="rounded-xl border border-zinc-200 bg-white p-6 shadow-sm">
                <p className="text-zinc-900">Welcome to Converse, {auth.user?.name}.</p>
                <p className="mt-1 text-sm text-zinc-500">
                    Workspaces and channels will show up here once you create or join one.
                </p>
            </div>
        </AppLayout>
    );
};

export default Dashboard;
