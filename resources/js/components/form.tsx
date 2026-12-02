import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode } from 'react';

const Field = ({
    label,
    error,
    aside,
    ...input
}: InputHTMLAttributes<HTMLInputElement> & { label: string; name: string; error?: string; aside?: ReactNode }) => {
    return (
        <div className="flex flex-col gap-1.5">
            <div className="flex items-baseline justify-between">
                <label htmlFor={input.name} className="text-sm font-medium text-zinc-800">
                    {label}
                </label>
                {aside}
            </div>
            <input
                id={input.name}
                aria-invalid={error ? true : undefined}
                className="rounded-md border border-zinc-300 bg-white px-3 py-2 text-sm text-zinc-900 shadow-xs outline-none transition placeholder:text-zinc-400 focus:border-indigo-500 focus:ring-3 focus:ring-indigo-500/20 read-only:bg-zinc-50 read-only:text-zinc-500 aria-invalid:border-red-500"
                {...input}
            />
            {error && <p className="text-sm text-red-600">{error}</p>}
        </div>
    );
};

const SubmitButton = ({ children, ...button }: ButtonHTMLAttributes<HTMLButtonElement>) => {
    return (
        <button
            type="submit"
            className="rounded-md bg-indigo-600 px-4 py-2 text-sm font-semibold text-white shadow-xs transition hover:bg-indigo-500 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 disabled:opacity-60"
            {...button}
        >
            {children}
        </button>
    );
};

export { Field, SubmitButton };
