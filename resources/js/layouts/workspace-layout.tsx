import { Form, Head, Link, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import type { Channel, Workspace } from '@/types/models';

interface Props {
    title: string;
    workspace: Workspace;
    channels: Channel[];
    activeChannelId?: number;
    header: ReactNode;
    children: ReactNode;
}

const WorkspaceLayout = ({ title, workspace, channels, activeChannelId, header, children }: Props) => {
    const { props, flash } = usePage();
    const { auth } = props;
    const [addingChannel, setAddingChannel] = useState(false);
    const base = `/workspaces/${workspace.slug}`;

    return (
        <>
            <Head title={`${title} · ${workspace.name}`} />
            <div className="flex h-screen bg-white">
                <aside className="flex w-64 shrink-0 flex-col bg-zinc-900 text-zinc-300">
                    <div className="flex items-center justify-between border-b border-white/10 px-4 py-3">
                        <span className="truncate font-semibold text-white">{workspace.name}</span>
                        <Link href="/dashboard" className="text-xs text-zinc-400 hover:text-white">
                            Switch
                        </Link>
                    </div>

                    <nav className="flex-1 overflow-y-auto px-2 py-3 text-sm">
                        <div className="flex items-center justify-between px-2 pb-1 text-xs font-medium tracking-wide text-zinc-500 uppercase">
                            Channels
                            <button
                                type="button"
                                onClick={() => setAddingChannel((adding) => !adding)}
                                aria-label="Add a channel"
                                aria-expanded={addingChannel}
                                className="rounded px-1 text-base leading-none text-zinc-400 hover:bg-white/10 hover:text-white"
                            >
                                +
                            </button>
                        </div>

                        {addingChannel && (
                            <Form
                                action={`${base}/channels`}
                                method="post"
                                onSuccess={() => setAddingChannel(false)}
                                className="mx-1 mb-2 flex flex-col gap-1.5"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <input
                                            name="name"
                                            placeholder="new-channel"
                                            aria-label="Channel name"
                                            autoFocus
                                            className="rounded bg-white/10 px-2 py-1 text-sm text-white placeholder:text-zinc-500 focus:ring-2 focus:ring-indigo-500 focus:outline-none"
                                        />
                                        <input
                                            name="topic"
                                            placeholder="Topic (optional)"
                                            aria-label="Channel topic"
                                            className="rounded bg-white/10 px-2 py-1 text-sm text-white placeholder:text-zinc-500 focus:ring-2 focus:ring-indigo-500 focus:outline-none"
                                        />
                                        {(errors.name || errors.topic) && (
                                            <p className="text-xs text-red-400">{errors.name ?? errors.topic}</p>
                                        )}
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="rounded bg-indigo-600 px-2 py-1 text-xs font-semibold text-white hover:bg-indigo-500 disabled:opacity-60"
                                        >
                                            Create channel
                                        </button>
                                    </>
                                )}
                            </Form>
                        )}

                        <ul className="flex flex-col gap-0.5">
                            {channels.map((channel) => (
                                <li key={channel.id}>
                                    <Link
                                        href={`${base}/channels/${channel.id}`}
                                        className={`block rounded px-2 py-1 ${
                                            channel.id === activeChannelId
                                                ? 'bg-indigo-600 text-white'
                                                : 'hover:bg-white/10 hover:text-white'
                                        }`}
                                    >
                                        <span className="text-zinc-500"># </span>
                                        {channel.name}
                                    </Link>
                                </li>
                            ))}
                        </ul>

                        <Link
                            href={`${base}/members`}
                            className="mt-4 block rounded px-2 py-1 hover:bg-white/10 hover:text-white"
                        >
                            Members
                        </Link>
                    </nav>

                    {auth.user && (
                        <div className="border-t border-white/10 px-4 py-3 text-sm">
                            <p className="font-medium text-white">{auth.user.name}</p>
                            <Link
                                href="/logout"
                                method="delete"
                                as="button"
                                className="text-xs text-zinc-400 hover:text-white hover:underline"
                            >
                                Log out
                            </Link>
                        </div>
                    )}
                </aside>

                <main className="flex min-w-0 flex-1 flex-col">
                    <header className="border-b border-zinc-200 px-6 py-3">{header}</header>
                    {typeof flash.toast === 'string' && (
                        <div
                            role="status"
                            className="mx-6 mt-4 rounded-md bg-green-50 px-3 py-2 text-sm text-green-700"
                        >
                            {flash.toast}
                        </div>
                    )}
                    <div className="flex-1 overflow-y-auto px-6 py-4">{children}</div>
                </main>
            </div>
        </>
    );
};

export { WorkspaceLayout };
