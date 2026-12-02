import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    description: string;
    children: ReactNode;
}

const AuthLayout = ({ title, description, children }: Props) => {
    const { status } = usePage().props;

    return (
        <>
            <Head title={title} />
            <div className="flex min-h-screen flex-col items-center justify-center bg-zinc-50 px-6 py-12">
                <Link href="/" className="mb-8 flex items-center gap-2 text-lg font-semibold text-zinc-900">
                    <span className="grid size-8 place-items-center rounded-lg bg-indigo-600 text-white">C</span>
                    Converse
                </Link>
                <main className="w-full max-w-sm rounded-xl border border-zinc-200 bg-white p-8 shadow-sm">
                    <h1 className="text-xl font-semibold text-zinc-900">{title}</h1>
                    <p className="mt-1 text-sm text-zinc-500">{description}</p>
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

export { AuthLayout };
