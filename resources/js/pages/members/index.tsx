import { Form } from '@inertiajs/react';

import { Field, SubmitButton } from '@/components/form';
import { WorkspaceLayout } from '@/layouts/workspace-layout';
import type { Channel, Member, Workspace } from '@/types/models';

interface Props {
    workspace: Workspace & { members: Member[] };
    channels: Channel[];
    canAddMembers: boolean;
}

const Index = ({ workspace, channels, canAddMembers }: Props) => {
    return (
        <WorkspaceLayout
            title="Members"
            workspace={workspace}
            channels={channels}
            header={<h1 className="font-semibold text-zinc-900">Members</h1>}
        >
            <div className="flex max-w-2xl flex-col gap-6">
                {canAddMembers && (
                    <Form
                        action={`/workspaces/${workspace.slug}/members`}
                        method="post"
                        resetOnSuccess
                        className="flex items-end gap-3 rounded-lg border border-zinc-200 p-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <div className="flex-1">
                                    <Field
                                        label="Add someone by email"
                                        name="email"
                                        type="email"
                                        placeholder="teammate@example.com"
                                        required
                                        error={errors.email}
                                    />
                                </div>
                                <SubmitButton disabled={processing}>Add member</SubmitButton>
                            </>
                        )}
                    </Form>
                )}

                <ul className="divide-y divide-zinc-200 rounded-lg border border-zinc-200">
                    {workspace.members.map((member) => (
                        <li key={member.id} className="flex items-center justify-between px-4 py-3">
                            <div>
                                <p className="font-medium text-zinc-900">{member.name}</p>
                                <p className="text-sm text-zinc-500">{member.email}</p>
                            </div>
                            <span
                                className={`rounded-full px-2 py-0.5 text-xs font-medium ${
                                    member.join.role === 'owner'
                                        ? 'bg-indigo-50 text-indigo-700'
                                        : 'bg-zinc-100 text-zinc-600'
                                }`}
                            >
                                {member.join.role === 'owner' ? 'Owner' : 'Member'}
                            </span>
                        </li>
                    ))}
                </ul>
            </div>
        </WorkspaceLayout>
    );
};

export default Index;
