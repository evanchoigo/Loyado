export interface AnsiSegment {
  text: string;
  fg?: string;
  bg?: string;
  bold?: boolean;
  dim?: boolean;
  italic?: boolean;
  underline?: boolean;
}

const ANSI_COLORS: Record<number, string> = {
  30: "var(--ansi-black)",
  31: "var(--ansi-red)",
  32: "var(--ansi-green)",
  33: "var(--ansi-yellow)",
  34: "var(--ansi-blue)",
  35: "var(--ansi-magenta)",
  36: "var(--ansi-cyan)",
  37: "var(--ansi-white)",
  90: "var(--ansi-bright-black)",
  91: "var(--ansi-bright-red)",
  92: "var(--ansi-bright-green)",
  93: "var(--ansi-bright-yellow)",
  94: "var(--ansi-bright-blue)",
  95: "var(--ansi-bright-magenta)",
  96: "var(--ansi-bright-cyan)",
  97: "var(--ansi-bright-white)",
};

const ANSI_BG_COLORS: Record<number, string> = {
  40: "var(--ansi-black)",
  41: "var(--ansi-red)",
  42: "var(--ansi-green)",
  43: "var(--ansi-yellow)",
  44: "var(--ansi-blue)",
  45: "var(--ansi-magenta)",
  46: "var(--ansi-cyan)",
  47: "var(--ansi-white)",
  100: "var(--ansi-bright-black)",
  101: "var(--ansi-bright-red)",
  102: "var(--ansi-bright-green)",
  103: "var(--ansi-bright-yellow)",
  104: "var(--ansi-bright-blue)",
  105: "var(--ansi-bright-magenta)",
  106: "var(--ansi-bright-cyan)",
  107: "var(--ansi-bright-white)",
};

function color256(n: number): string | undefined {
  if (n < 0 || n > 255) return undefined;
  if (n < 8) return ANSI_COLORS[30 + n];
  if (n < 16) return ANSI_COLORS[90 + (n - 8)];
  if (n < 232) {
    const idx = n - 16;
    const r = Math.floor(idx / 36);
    const g = Math.floor((idx % 36) / 6);
    const b = idx % 6;
    const toVal = (c: number) => (c === 0 ? 0 : 55 + c * 40);
    return `rgb(${toVal(r)}, ${toVal(g)}, ${toVal(b)})`;
  }
  const gray = 8 + (n - 232) * 10;
  return `rgb(${gray}, ${gray}, ${gray})`;
}

// eslint-disable-next-line no-control-regex
const ANSI_REGEX = /\x1B\[([0-9;]*)m|\x1B\][^\x07]*(?:\x07|\x1B\\)|\x1B\[[0-9;?]*[ -/]*[@-~]/g;

export function stripAnsi(input: string): string {
  return input.replace(ANSI_REGEX, "");
}

export function parseAnsi(input: string): AnsiSegment[] {
  const segments: AnsiSegment[] = [];
  let fg: string | undefined;
  let bg: string | undefined;
  let bold = false;
  let dim = false;
  let italic = false;
  let underline = false;

  let lastIndex = 0;
  ANSI_REGEX.lastIndex = 0;
  let match: RegExpExecArray | null;

  while ((match = ANSI_REGEX.exec(input)) !== null) {
    if (match.index > lastIndex) {
      segments.push({
        text: input.slice(lastIndex, match.index),
        fg,
        bg,
        bold,
        dim,
        italic,
        underline,
      });
    }
    lastIndex = ANSI_REGEX.lastIndex;

    if (match[1] !== undefined) {
      const codes = match[1] === "" ? [0] : match[1].split(";").map((c) => Number.parseInt(c, 10));
      for (let i = 0; i < codes.length; i++) {
        const code = Number.isNaN(codes[i]) ? 0 : codes[i];
        if (code === 0) {
          fg = undefined;
          bg = undefined;
          bold = false;
          dim = false;
          italic = false;
          underline = false;
        } else if (code === 1) {
          bold = true;
        } else if (code === 2) {
          dim = true;
        } else if (code === 3) {
          italic = true;
        } else if (code === 4) {
          underline = true;
        } else if (code === 22) {
          bold = false;
          dim = false;
        } else if (code === 23) {
          italic = false;
        } else if (code === 24) {
          underline = false;
        } else if (code === 39) {
          fg = undefined;
        } else if (code === 49) {
          bg = undefined;
        } else if (ANSI_COLORS[code]) {
          fg = ANSI_COLORS[code];
        } else if (ANSI_BG_COLORS[code]) {
          bg = ANSI_BG_COLORS[code];
        } else if (code === 38 && codes[i + 1] === 5 && codes[i + 2] !== undefined) {
          fg = color256(codes[i + 2]);
          i += 2;
        } else if (code === 48 && codes[i + 1] === 5 && codes[i + 2] !== undefined) {
          bg = color256(codes[i + 2]);
          i += 2;
        } else if (
          code === 38 &&
          codes[i + 1] === 2 &&
          codes[i + 4] !== undefined
        ) {
          fg = `rgb(${codes[i + 2]}, ${codes[i + 3]}, ${codes[i + 4]})`;
          i += 4;
        } else if (
          code === 48 &&
          codes[i + 1] === 2 &&
          codes[i + 4] !== undefined
        ) {
          bg = `rgb(${codes[i + 2]}, ${codes[i + 3]}, ${codes[i + 4]})`;
          i += 4;
        }
      }
    }
  }

  if (lastIndex < input.length) {
    segments.push({
      text: input.slice(lastIndex),
      fg,
      bg,
      bold,
      dim,
      italic,
      underline,
    });
  }

  if (segments.length === 0) {
    segments.push({ text: "" });
  }
  return segments;
}
