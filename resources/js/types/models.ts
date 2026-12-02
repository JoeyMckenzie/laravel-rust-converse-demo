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

export interface Attachment {
    id: number;
    message_id: number;
    name: string;
    content_type: string | null;
    size: number;
}

export interface Message {
    id: number;
    channel_id: number;
    user_id: number;
    body: string;
    created_at: string;
    user: { id: number; name: string };
    attachments: Attachment[];
}

/** Unread messages per channel ID; channels with nothing unread are absent. */
export type UnreadCounts = Record<string, number>;
