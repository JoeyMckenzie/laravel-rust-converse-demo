import { Link } from '@astryxdesign/core/Link';
import { Text } from '@astryxdesign/core/Text';
import { TextInput } from '@astryxdesign/core/TextInput';
import { useForm } from '@inertiajs/react';

import { AuthForm, errorStatus } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';
import type { ForgotPassword as ForgotPasswordForm } from '@/types/generated';
import { passwordResetLinks, sessions } from '@/routes';

const ForgotPassword = () => {
    const form = useForm<ForgotPasswordForm>({ email: '' });

    return (
        <AuthLayout title="Forgot your password?" description="Enter your email and we'll send you a reset link.">
            <AuthForm
                submitLabel="Email reset link"
                processing={form.processing}
                onSubmit={() => form.submit(passwordResetLinks.store())}
                footer={
                    <Text justify="center" as="p">
                        <Link href={sessions.create().url}>Back to log in</Link>
                    </Text>
                }
            >
                <TextInput
                    label="Email"
                    type="email"
                    htmlName="email"
                    autoComplete="username"
                    hasAutoFocus
                    value={form.data.email}
                    onChange={(value) => form.setData('email', value)}
                    status={errorStatus(form.errors.email)}
                />
            </AuthForm>
        </AuthLayout>
    );
};

export default ForgotPassword;
