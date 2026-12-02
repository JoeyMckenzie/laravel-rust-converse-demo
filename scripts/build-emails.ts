// Renders the React Email templates in resources/emails into the minijinja views Laravel sends, at the same
// path under resources/views: mail/*.html for the app's mailables, and vendor/laravel/auth/*.html for the
// framework's verification and password reset emails.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const templates = 'resources/emails';
const views = 'resources/views';
// `email export` empties its output directory first, so it never writes into resources/views itself...
const exported = 'node_modules/.cache/converse-emails';

// React escapes quotes, ampersands, and angle brackets in text and attributes, which breaks minijinja tags
// such as {{ "#" ~ channel }} or {% if total > 1 %}. Values are still escaped by minijinja when it renders...
const entities: Record<string, string> = {
    '&quot;': '"',
    '&#x27;': "'",
    '&#39;': "'",
    '&amp;': '&',
    '&lt;': '<',
    '&gt;': '>',
};
const unescapeTags = (html: string) =>
    html.replace(/\{\{.*?\}\}|\{%.*?%\}/gs, (tag) =>
        tag.replace(/&(?:quot|#x27|#39|amp|lt|gt);/g, (entity) => entities[entity]),
    );

execFileSync('email', ['export', '--dir', templates, '--outDir', exported, '--pretty', '--silent'], {
    stdio: 'inherit',
});

const files = readdirSync(exported, { recursive: true, encoding: 'utf8' }).filter((file) => file.endsWith('.html'));
for (const file of files) {
    // React separates adjacent text with empty comments, which only add noise to the views...
    const html = unescapeTags(readFileSync(join(exported, file), 'utf8')).replaceAll('<!-- -->', '');
    const header = `{#- Generated from ${templates}/${file.replace(/\.html$/, '.tsx')} by \`npm run emails:build\`; edit that instead. -#}\n`;

    mkdirSync(dirname(join(views, file)), { recursive: true });
    writeFileSync(join(views, file), header + html);
}
rmSync(exported, { recursive: true });

console.log(`Exported ${files.length} emails into ${views}: ${files.join(', ')}`);
