import { TextInput } from '@astryxdesign/core/TextInput';
import { useForm } from '@inertiajs/react';

import { AuthForm, errorStatus } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';

import type { ResetPassword as ResetPasswordForm, ResetPasswordProps } from '@/types/generated';
import { newPasswords } from '@/routes';

const ResetPassword = ({ token, email }: ResetPasswordProps) => {
    const form = useForm<ResetPasswordForm & { password_confirmation: string }>({
        token,
        email,
        password: '',
        password_confirmation: '',
    });

    return (
        <AuthLayout title="Set a new password" description="Choose a new password for your account.">
            <AuthForm
                submitLabel="Reset password"
                processing={form.processing}
                onSubmit={() =>
                    form.submit(newPasswords.store(), {
                        onError: () => form.reset('password', 'password_confirmation'),
                    })
                }
            >
                <TextInput
                    label="Email"
                    type="email"
                    htmlName="email"
                    autoComplete="username"
                    isReadOnly
                    value={form.data.email}
                    status={errorStatus(form.errors.email)}
                />
                <TextInput
                    label="New password"
                    type="password"
                    htmlName="password"
                    autoComplete="new-password"
                    hasAutoFocus
                    value={form.data.password}
                    onChange={(value) => form.setData('password', value)}
                    status={errorStatus(form.errors.password)}
                />
                <TextInput
                    label="Confirm new password"
                    type="password"
                    htmlName="password_confirmation"
                    autoComplete="new-password"
                    value={form.data.password_confirmation}
                    onChange={(value) => form.setData('password_confirmation', value)}
                    status={errorStatus(form.errors.password_confirmation)}
                />
            </AuthForm>
        </AuthLayout>
    );
};

export default ResetPassword;
