export interface Workspace {
    id: number;
    name: string;
    slug: string;
    owner_id: number;
}

export interface Channel {
    id: number;
    workspace_id: number;
    name: string;
    topic: string | null;
}

export interface Member {
    id: number;
    name: string;
    email: string;
    join: { role: 'owner' | 'member'; created_at: string };
}
