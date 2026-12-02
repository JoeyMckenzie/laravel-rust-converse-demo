import { Form, Link } from '@inertiajs/react';

import { SubmitButton } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';

interface Props {
    email: string;
}

const VerifyEmail = ({ email }: Props) => {
    return (
        <AuthLayout title="Verify your email" description={`We sent a verification link to ${email}.`}>
            <div className="flex flex-col gap-4">
                <p className="text-sm text-zinc-600">
                    Open the link in that email to finish setting up your account. Didn't get it?
                </p>
                <Form action="/verify-email" method="post" className="flex flex-col">
                    {({ processing }) => <SubmitButton disabled={processing}>Resend verification email</SubmitButton>}
                </Form>
                <Link
                    href="/logout"
                    method="delete"
                    as="button"
                    className="text-sm text-zinc-500 underline-offset-4 hover:underline"
                >
                    Log out
                </Link>
            </div>
        </AuthLayout>
    );
};

export default VerifyEmail;
