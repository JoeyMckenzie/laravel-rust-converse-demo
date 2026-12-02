import { Button, Layout, Paragraph, Subcopy, Title } from '../_components/layout';

const InvitationReminderEmail = () => (
    <Layout
        preview="{{ inviter }} is still waiting for you in {{ workspace }}"
        reason="You're getting this email because someone invited this address to a workspace."
    >
        <Title>Your invite to {'{{ workspace }}'} is waiting</Title>
        <Paragraph>
            {'{{ inviter }}'} invited you to <strong>{'{{ workspace }}'}</strong> on Converse a few days ago, and the
            invite is still open.
        </Paragraph>
        <Paragraph>Log in, or create an account with this email address, to join.</Paragraph>
        <Button href="{{ url }}">Join {'{{ workspace }}'}</Button>
        <Paragraph secondary>This invite expires {'{{ expires }}'}.</Paragraph>
        <Subcopy url="{{ url }}" />
    </Layout>
);

export default InvitationReminderEmail;
