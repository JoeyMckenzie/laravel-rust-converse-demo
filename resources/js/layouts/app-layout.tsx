import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

const AppLayout = ({ title, children }: Props) => {
    const { auth, status } = usePage().props;

    return (
        <>
            <Head title={title} />
            <div className="flex min-h-screen bg-zinc-50">
                <aside className="flex w-60 shrink-0 flex-col bg-zinc-900 text-zinc-300">
                    <Link href="/dashboard" className="flex items-center gap-2 px-5 py-4 font-semibold text-white">
                        <span className="grid size-7 place-items-center rounded-md bg-indigo-600 text-sm">C</span>
                        Converse
                    </Link>
                    <nav className="flex flex-1 flex-col gap-1 px-3 text-sm">
                        <Link href="/dashboard" className="rounded-md bg-white/10 px-3 py-1.5 text-white">
                            Dashboard
                        </Link>
                    </nav>
                    {auth.user && (
                        <div className="border-t border-white/10 px-5 py-4 text-sm">
                            <p className="font-medium text-white">{auth.user.name}</p>
                            <p className="truncate text-xs text-zinc-400">{auth.user.email}</p>
                            <Link
                                href="/logout"
                                method="delete"
                                as="button"
                                className="mt-3 text-xs text-zinc-400 underline-offset-4 hover:text-white hover:underline"
                            >
                                Log out
                            </Link>
                        </div>
                    )}
                </aside>
                <main className="flex-1 px-10 py-8">
                    <h1 className="text-2xl font-semibold text-zinc-900">{title}</h1>
                    {status && (
                        <div role="status" className="mt-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-700">
                            {status}
                        </div>
                    )}
                    <div className="mt-6">{children}</div>
                </main>
            </div>
        </>
    );
};

export { AppLayout };
