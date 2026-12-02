// The converse theme's tokens as values email clients understand: opaque hex colors, pixel sizes, and font
// stacks. Astryx writes its tokens as CSS variables with light-dark(), oklch(), and alpha hex, which most
// clients ignore, so this reads the theme `npm run theme:build` generates and resolves the light values.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const css = readFileSync(resolve('src/themes/converse/converse.css'), 'utf8');
const tokens = declarations(css);

const surface = color('--color-background-surface', '#ffffff');

export const theme = {
    color: {
        body: color('--color-background-body', surface),
        surface,
        muted: color('--color-background-muted', surface),
        accent: color('--color-accent', surface),
        onAccent: color('--color-on-accent', surface),
        text: color('--color-text-primary', surface),
        textSecondary: color('--color-text-secondary', surface),
        border: color('--color-border', surface),
    },
    radius: {
        element: pixels('--radius-element'),
        container: pixels('--radius-container'),
    },
    font: {
        body: value('--font-family-body'),
        code: value('--font-family-code'),
    },
    size: {
        sm: pixels('--_scaled-font-size-sm'),
        base: pixels('--_scaled-font-size-base'),
        lg: pixels('--_scaled-font-size-lg'),
        xl: pixels('--_scaled-font-size-xl'),
    },
};

/** The custom properties of the theme's first `:scope` block, which holds every token. */
function declarations(stylesheet: string): Map<string, string> {
    const start = stylesheet.indexOf(':scope {', stylesheet.indexOf('@layer astryx-theme {'));
    const block = stylesheet.slice(start, stylesheet.indexOf('\n  }', start));

    return new Map([...block.matchAll(/(--[\w-]+):\s*([^;]+);/g)].map(([, name, raw]) => [name, raw.trim()]));
}

/** A token with its var() references followed and light-dark() reduced to the light value. */
function value(name: string): string {
    const raw = tokens.get(name);
    if (raw === undefined) throw new Error(`The converse theme has no ${name} token`);

    const resolved = raw.replace(/var\((--[\w-]+)(?:,\s*([^()]*))?\)/g, (_, ref: string, fallback?: string) =>
        tokens.has(ref) ? value(ref) : (fallback ?? ''),
    );

    return resolved.startsWith('light-dark(') ? topLevelArguments(resolved.slice(11, -1))[0] : resolved;
}

function topLevelArguments(list: string): string[] {
    const args = [''];
    let depth = 0;
    for (const char of list) {
        if (char === ',' && depth === 0) {
            args.push('');
            continue;
        }
        depth += char === '(' ? 1 : char === ')' ? -1 : 0;
        args[args.length - 1] += char;
    }

    return args.map((arg) => arg.trim());
}

/** A color token as six-digit hex, with any transparency blended onto `backdrop`. */
function color(name: string, backdrop: string): string {
    const [r, g, b, alpha] = rgba(value(name), name);
    const [br, bg, bb] = rgba(backdrop, 'the backdrop');
    const blend = (channel: number, under: number) => Math.round(channel * alpha + under * (1 - alpha));

    return `#${[blend(r, br), blend(g, bg), blend(b, bb)].map((channel) => channel.toString(16).padStart(2, '0')).join('')}`;
}

function rgba(css: string, name: string): [number, number, number, number] {
    const hex = css.match(/^#([\da-f]{3,8})$/i)?.[1];
    if (hex) {
        const digits = hex.length <= 4 ? hex.split('').map((digit) => digit + digit) : hex.match(/../g)!;
        const [r, g, b, a = 255] = digits.map((pair) => Number.parseInt(pair, 16));

        return [r, g, b, a / 255];
    }

    const oklch = css.match(/^oklch\(\s*([\d.]+%?)\s+([\d.]+)\s+([\d.]+)(?:\s*\/\s*([\d.]+%?))?\s*\)$/i);
    if (oklch) return oklchToRgba(oklch.slice(1));

    throw new Error(`${name} is ${css}, which isn't a hex or oklch() color`);
}

function oklchToRgba([lightness, chroma, hue, alpha = '1']: string[]): [number, number, number, number] {
    const fraction = (part: string) => (part.endsWith('%') ? Number.parseFloat(part) / 100 : Number.parseFloat(part));
    const [l, c, h] = [fraction(lightness), Number.parseFloat(chroma), (Number.parseFloat(hue) * Math.PI) / 180];
    const [a, b] = [c * Math.cos(h), c * Math.sin(h)];

    const lms = [
        (l + 0.3963377774 * a + 0.2158037573 * b) ** 3,
        (l - 0.1055613458 * a - 0.0638541728 * b) ** 3,
        (l - 0.0894841775 * a - 1.291485548 * b) ** 3,
    ];
    const linear = [
        4.0767416621 * lms[0] - 3.3077115913 * lms[1] + 0.2309699292 * lms[2],
        -1.2684380046 * lms[0] + 2.6097574011 * lms[1] - 0.3413193965 * lms[2],
        -0.0041960863 * lms[0] - 0.7034186147 * lms[1] + 1.707614701 * lms[2],
    ];
    const [r, g, bl] = linear.map((channel) => {
        const srgb = channel <= 0.0031308 ? 12.92 * channel : 1.055 * channel ** (1 / 2.4) - 0.055;

        return Math.round(Math.min(Math.max(srgb, 0), 1) * 255);
    });

    return [r, g, bl, fraction(alpha)];
}

/** A size token in pixels, at the default text scale for font sizes. */
function pixels(name: string): number {
    const size = value(name).match(/([\d.]+)(rem|px)/);
    if (!size) throw new Error(`${name} is ${value(name)}, which has no rem or px size`);

    return size[2] === 'rem' ? Number.parseFloat(size[1]) * 16 : Number.parseFloat(size[1]);
}
