import { usePage } from '@inertiajs/react';
import { render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vite-plus/test';

import { FlashBanner } from '@/components/flash-banner';

vi.mock('@inertiajs/react', () => ({ usePage: vi.fn() }));

function visit(page: { status?: string; toast?: unknown }) {
    vi.mocked(usePage).mockReturnValue({
        props: { status: page.status },
        flash: { toast: page.toast },
    } as unknown as ReturnType<typeof usePage>);
    return render(<FlashBanner />);
}

describe('FlashBanner', () => {
    it('prefers a toast flash over the session status', () => {
        visit({ status: 'Password reset.', toast: 'Channel created.' });

        expect(screen.getByText('Channel created.')).toBeTruthy();
        expect(screen.queryByText('Password reset.')).toBeNull();
    });

    it('falls back to the session status when the toast is not a string', () => {
        visit({ status: 'Password reset.', toast: { message: 'ignored' } });

        expect(screen.getByText('Password reset.')).toBeTruthy();
    });

    it('renders nothing without a message', () => {
        const { container } = visit({});

        expect(container.innerHTML).toBe('');
    });
});
