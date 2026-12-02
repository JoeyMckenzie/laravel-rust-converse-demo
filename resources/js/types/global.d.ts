import '@inertiajs/core';

import type { SharedAuth } from '@/types/generated';

declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: SharedAuth;
        };
    }
}
