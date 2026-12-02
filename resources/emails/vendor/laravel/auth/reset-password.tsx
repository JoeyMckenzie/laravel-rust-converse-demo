// Replaces the framework's view for the email `Passwords::send_reset_link` queues, which reads `url` and `minutes`.
import { Button, Layout, Paragraph, Subcopy, Title } from '../../../_components/layout';

const ResetPassword = () => (
    <Layout preview="Reset the password for your Converse account">
        <Title>Reset your password</Title>
        <Paragraph>
            We received a request to reset the password for your Converse account. Use the button below to choose a new
            password.
        </Paragraph>
        <Button href="{{ url }}">Reset password</Button>
        <Paragraph secondary>
            This link expires in {'{{ minutes }}'} minutes. If you didn't ask to reset your password, you can ignore
            this email.
        </Paragraph>
        <Subcopy url="{{ url }}" />
    </Layout>
);

export default ResetPassword;
