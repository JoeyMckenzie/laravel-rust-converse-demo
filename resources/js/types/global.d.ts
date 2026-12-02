import '@inertiajs/core';

export interface SharedUser {
    id: number;
    name: string;
    email: string;
    verified: boolean;
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: SharedUser | null };
        };
    }
}
