import { Link } from '@astryxdesign/core/Link';
import { Text } from '@astryxdesign/core/Text';
import { TextInput } from '@astryxdesign/core/TextInput';
import { useForm } from '@inertiajs/react';

import { AuthForm, errorStatus } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';
import type { SignUp } from '@/types/generated';
import { registrations, sessions } from '@/routes';

const Register = () => {
    const form = useForm<SignUp & { password_confirmation: string }>({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    return (
        <AuthLayout title="Create an account" description="Start a workspace and invite your team.">
            <AuthForm
                submitLabel="Create account"
                processing={form.processing}
                onSubmit={() =>
                    form.submit(registrations.store(), {
                        onError: () => form.reset('password', 'password_confirmation'),
                    })
                }
                footer={
                    <Text color="secondary" justify="center" as="p">
                        Already have an account? <Link href={sessions.create().url}>Log in</Link>
                    </Text>
                }
            >
                <TextInput
                    label="Name"
                    htmlName="name"
                    autoComplete="name"
                    hasAutoFocus
                    value={form.data.name}
                    onChange={(value) => form.setData('name', value)}
                    status={errorStatus(form.errors.name)}
                />
                <TextInput
                    label="Email"
                    type="email"
                    htmlName="email"
                    autoComplete="username"
                    value={form.data.email}
                    onChange={(value) => form.setData('email', value)}
                    status={errorStatus(form.errors.email)}
                />
                <TextInput
                    label="Password"
                    type="password"
                    htmlName="password"
                    autoComplete="new-password"
                    value={form.data.password}
                    onChange={(value) => form.setData('password', value)}
                    status={errorStatus(form.errors.password)}
                />
                <TextInput
                    label="Confirm password"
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

export default Register;
