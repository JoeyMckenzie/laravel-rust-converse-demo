import { Button, Layout, Paragraph, Subcopy, Title } from '../_components/layout';

const InvitationEmail = () => (
    <Layout
        preview="{{ inviter }} invited you to {{ workspace }} on Converse"
        reason="You're getting this email because someone invited this address to a workspace."
    >
        <Title>Join {'{{ workspace }}'} on Converse</Title>
        <Paragraph>
            {'{{ inviter }}'} invited you to <strong>{'{{ workspace }}'}</strong>, where the team chats in channels.
        </Paragraph>
        <Paragraph>Log in, or create an account with this email address, to join.</Paragraph>
        <Button href="{{ url }}">Join {'{{ workspace }}'}</Button>
        <Paragraph secondary>
            This invite expires {'{{ expires }}'}. If you weren't expecting it, you can ignore this email.
        </Paragraph>
        <Subcopy url="{{ url }}" />
    </Layout>
);

export default InvitationEmail;
