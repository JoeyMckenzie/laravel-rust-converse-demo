import { CheckboxInput } from '@astryxdesign/core/CheckboxInput';
import { Link } from '@astryxdesign/core/Link';
import { Text } from '@astryxdesign/core/Text';
import { TextInput } from '@astryxdesign/core/TextInput';
import { useForm } from '@inertiajs/react';

import { AuthForm, errorStatus } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';
import type { Login as LoginForm } from '@/types/generated';
import { passwordResetLinks, registrations, sessions } from '@/routes';

const Login = () => {
    const form = useForm<Required<LoginForm>>({ email: '', password: '', remember: false });

    return (
        <AuthLayout title="Log in" description="Welcome back. Log in to your workspaces.">
            <AuthForm
                submitLabel="Log in"
                processing={form.processing}
                onSubmit={() => form.submit(sessions.store(), { onError: () => form.reset('password') })}
                footer={
                    <Text color="secondary" justify="center" as="p">
                        New here? <Link href={registrations.create().url}>Create an account</Link>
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
                <TextInput
                    label="Password"
                    type="password"
                    htmlName="password"
                    autoComplete="current-password"
                    value={form.data.password}
                    onChange={(value) => form.setData('password', value)}
                    status={errorStatus(form.errors.password)}
                />
                <CheckboxInput
                    label="Remember me"
                    value={form.data.remember}
                    onChange={(checked) => form.setData('remember', checked)}
                />
                <Link href={passwordResetLinks.create().url}>Forgot your password?</Link>
            </AuthForm>
        </AuthLayout>
    );
};

export default Login;
