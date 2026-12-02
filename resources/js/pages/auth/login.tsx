import { Form, Link } from '@inertiajs/react';

import { Field, SubmitButton } from '@/components/form';
import { AuthLayout } from '@/layouts/auth-layout';

const Login = () => {
    return (
        <AuthLayout title="Log in" description="Welcome back. Log in to your workspaces.">
            <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            autoFocus
                            required
                            error={errors.email}
                        />
                        <Field
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                            aside={
                                <Link href="/forgot-password" className="text-xs text-indigo-600 hover:underline">
                                    Forgot password?
                                </Link>
                            }
                        />
                        <label className="flex items-center gap-2 text-sm text-zinc-700">
                            <input type="checkbox" name="remember" value="true" className="rounded border-zinc-300" />
                            Remember me
                        </label>
                        <SubmitButton disabled={processing}>{processing ? 'Logging in…' : 'Log in'}</SubmitButton>
                        <p className="text-center text-sm text-zinc-500">
                            New here?{' '}
                            <Link href="/register" className="font-medium text-indigo-600 hover:underline">
                                Create an account
                            </Link>
                        </p>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
};

export default Login;
