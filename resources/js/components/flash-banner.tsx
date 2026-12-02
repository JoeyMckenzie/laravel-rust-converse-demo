import { Banner } from '@astryxdesign/core/Banner';
import { usePage } from '@inertiajs/react';

/** Shows the session `status` notice and any Inertia `toast` flash as success banners. */
const FlashBanner = () => {
    const { props, flash } = usePage();
    const message = typeof flash.toast === 'string' ? flash.toast : props.status;

    return message ? <Banner status="success" title={message} isDismissable /> : null;
};

export { FlashBanner };
