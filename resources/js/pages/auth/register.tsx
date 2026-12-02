import { Form, Link } from '@inertiajs/react';

import { Field, SubmitButton } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';

const Register = () => {
    return (
        <AuthLayout title="Create an account" description="Start a workspace and invite your team.">
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" name="name" autoComplete="name" autoFocus required error={errors.name} />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <Field
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <SubmitButton disabled={processing}>
                            {processing ? 'Creating account…' : 'Create account'}
                        </SubmitButton>
                        <p className="text-center text-sm text-zinc-500">
                            Already have an account?{' '}
                            <Link href="/login" className="font-medium text-indigo-600 hover:underline">
                                Log in
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
};

export default Register;
