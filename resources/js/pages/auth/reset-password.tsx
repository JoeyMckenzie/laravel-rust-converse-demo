import { Form } from '@inertiajs/react';

import { Field, SubmitButton } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';

interface Props {
    token: string;
    email: string;
}

const ResetPassword = ({ token, email }: Props) => {
    return (
        <AuthLayout title="Set a new password" description="Choose a new password for your account.">
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={email}
                            readOnly
                            error={errors.email}
                        />
                        <Field
                            label="New password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            autoFocus
                            required
                            error={errors.password}
                        />
                        <Field
                            label="Confirm new password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <SubmitButton disabled={processing}>Reset password</SubmitButton>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
};

export default ResetPassword;
