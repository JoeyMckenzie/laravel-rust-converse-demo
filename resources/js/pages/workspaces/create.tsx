import { Form, Link } from '@inertiajs/react';

import { Field, SubmitButton } from '@/components/form';
import { AppLayout } from '@/layouts/app-layout';

const Create = () => {
    return (
        <AppLayout title="Create a workspace">
            <Form
                action="/workspaces"
                method="post"
                className="flex max-w-md flex-col gap-4 rounded-xl border border-zinc-200 bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Workspace name"
                            name="name"
                            placeholder="Acme Inc."
                            autoFocus
                            required
                            error={errors.name}
                        />
                        <p className="text-sm text-zinc-500">We'll create a #general channel and make you the owner.</p>
                        <div className="flex items-center gap-3">
                            <SubmitButton disabled={processing}>Create workspace</SubmitButton>
                            <Link href="/dashboard" className="text-sm text-zinc-500 hover:underline">
                                Cancel
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
};

export default Create;
