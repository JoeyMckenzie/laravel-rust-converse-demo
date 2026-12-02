// Replaces the framework's view for the email `EmailVerification::send_link` queues, which reads `url` and `minutes`.
import { Button, Layout, Paragraph, Subcopy, Title } from '../../../_components/layout';

const VerifyEmail = () => (
    <Layout preview="Verify the email address for your Converse account">
        <Title>Verify your email address</Title>
        <Paragraph>Use the button below to verify the email address for your Converse account.</Paragraph>
        <Button href="{{ url }}">Verify email address</Button>
        <Paragraph secondary>
            This link expires in {'{{ minutes }}'} minutes. If you didn't create an account, you can ignore this email.
        </Paragraph>
        <Subcopy url="{{ url }}" />
    </Layout>
);

export default VerifyEmail;
