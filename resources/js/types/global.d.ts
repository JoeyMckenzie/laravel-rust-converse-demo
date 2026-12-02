import '@inertiajs/core';

export interface SharedUser {
    id: number;
    name: string;
    email: string;
    verified: boolean;
}

/** Where the browser reaches Reverb; `null` when the app doesn't broadcast to Reverb. */
export interface SharedReverb {
    key: string;
    host: string;
    port: number;
    scheme: 'http' | 'https';
}

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: SharedUser | null };
            reverb: SharedReverb | null;
        };
    }
}
