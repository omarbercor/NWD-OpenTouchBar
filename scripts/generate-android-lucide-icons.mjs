import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const ROOT = 'O:/Desarrollo/PhoenixDeck';
const CATALOG_PATHS = [
  path.join(ROOT, 'web-studio/src/icons/catalogCore.ts'),
  path.join(ROOT, 'web-studio/src/icons/catalogExtended.ts'),
];
const HUGEICONS_ESM = path.join(ROOT, 'web-studio/node_modules/@hugeicons/core-free-icons/dist/esm/index.js');
const DRAWABLE_OUT_DIR = path.join(ROOT, 'android-client/app/src/main/res/drawable');
const REGISTRY_OUT_PATH = path.join(
  ROOT,
  'android-client/app/src/main/java/com/phoenixdeck/client/ui/theme/LucideIconRegistry.java',
);

function fmt(num) {
  return Number(num.toFixed(4)).toString();
}

function nodeToPathElement(tag, attrs = {}) {
  let d = '';
  switch (tag) {
    case 'path':
      d = String(attrs.d || '').trim();
      break;
    case 'line':
      d = `M${attrs.x1},${attrs.y1} L${attrs.x2},${attrs.y2}`;
      break;
    case 'circle': {
      const [cx, cy, r] = [Number(attrs.cx || 0), Number(attrs.cy || 0), Number(attrs.r || 0)];
      d = `M${fmt(cx - r)},${fmt(cy)} a${fmt(r)},${fmt(r)} 0 1,0 ${fmt(2 * r)},0 a${fmt(r)},${fmt(r)} 0 1,0 ${fmt(-2 * r)},0`;
      break;
    }
    case 'ellipse': {
      const [cx, cy, rx, ry] = [Number(attrs.cx || 0), Number(attrs.cy || 0), Number(attrs.rx || 0), Number(attrs.ry || 0)];
      d = `M${fmt(cx - rx)},${fmt(cy)} a${fmt(rx)},${fmt(ry)} 0 1,0 ${fmt(2 * rx)},0 a${fmt(rx)},${fmt(ry)} 0 1,0 ${fmt(-2 * rx)},0`;
      break;
    }
    case 'rect': {
      const [x, y, w, h] = [Number(attrs.x || 0), Number(attrs.y || 0), Number(attrs.width || 0), Number(attrs.height || 0)];
      const [rawRx, rawRy] = [Number(attrs.rx || 0), Number(attrs.ry || 0)];
      if (rawRx > 0 || rawRy > 0) {
        const rx = Math.min(rawRx || rawRy, w / 2);
        const ry = Math.min(rawRy || rawRx, h / 2);
        const [lw, lh] = [w - 2 * rx, h - 2 * ry];
        d = `M${fmt(x + rx)},${fmt(y)} h${fmt(lw)} a${fmt(rx)},${fmt(ry)} 0 0,1 ${fmt(rx)},${fmt(ry)} v${fmt(lh)} a${fmt(rx)},${fmt(ry)} 0 0,1 ${fmt(-rx)},${fmt(ry)} h${fmt(-lw)} a${fmt(rx)},${fmt(ry)} 0 0,1 ${fmt(-rx)},${fmt(-ry)} v${fmt(-lh)} a${fmt(rx)},${fmt(ry)} 0 0,1 ${fmt(rx)},${fmt(-ry)} Z`;
      } else {
        d = `M${fmt(x)},${fmt(y)} h${fmt(w)} v${fmt(h)} h${fmt(-w)} Z`;
      }
      break;
    }
    default:
      throw new Error(`Unsupported Hugeicons SVG primitive <${tag}>`);
  }

  const hasFill = attrs.fill && attrs.fill !== 'none';
  const fillAttr = hasFill ? '\n        android:fillColor="#FFFFFF"' : '';
  const hasStroke = !attrs.stroke || attrs.stroke !== 'none';
  const strokeAttrs = hasStroke
    ? `\n        android:strokeColor="#FFFFFF"\n        android:strokeWidth="1.75"\n        android:strokeLineCap="round"\n        android:strokeLineJoin="round"`
    : '';
  return `    <path\n        android:pathData="${d}"${fillAttr}${strokeAttrs} />`;
}

function buildVectorXml(nodes) {
  const pathElements = nodes.map(([tag, attrs]) => nodeToPathElement(tag, attrs)).join('\n');
  return `<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="24dp"
    android:height="24dp"
    android:viewportWidth="24"
    android:viewportHeight="24">
${pathElements}
</vector>
`;
}

async function main() {
  const checkOnly = process.argv.includes('--check');
  const huge = await import(pathToFileURL(HUGEICONS_ESM).href);

  const entries = CATALOG_PATHS.flatMap((filePath) => {
    const src = fs.readFileSync(filePath, 'utf8');
    return [...src.matchAll(/key:\s*'([^']+)'[^}]+icon:\s*(\w+)/g)].map((m) => ({
      key: m[1],
      component: m[2],
    }));
  });

  if (entries.length === 0) {
    throw new Error('Parsed 0 icon entries from icon catalogs');
  }
  entries.push({ key: 'circle', component: 'CircleIcon' });

  if (!checkOnly) {
    fs.mkdirSync(DRAWABLE_OUT_DIR, { recursive: true });
    for (const existing of fs.readdirSync(DRAWABLE_OUT_DIR)) {
      if (existing.startsWith('ic_lucide_') && existing.endsWith('.xml')) {
        fs.unlinkSync(path.join(DRAWABLE_OUT_DIR, existing));
      }
    }
  }

  const uniqueKeys = [];
  const seenKeys = new Set();
  for (const { key, component } of entries) {
    if (!/^[a-z0-9_]+$/.test(key)) {
      throw new Error(`Invalid Android resource icon key "${key}"`);
    }
    if (seenKeys.has(key)) continue;
    seenKeys.add(key);
    uniqueKeys.push(key);

    const nodes = huge[component];
    if (!Array.isArray(nodes)) {
      throw new Error(`Missing Hugeicons export "${component}" for key "${key}"`);
    }
    const xml = buildVectorXml(nodes);
    if (!checkOnly) {
      fs.writeFileSync(path.join(DRAWABLE_OUT_DIR, `ic_lucide_${key}.xml`), xml, 'utf8');
    }
  }

  if (checkOnly) {
    console.log(`Verified ${uniqueKeys.length} Hugeicons Free icons (--check)`);
    return;
  }

  const mapEntries = uniqueKeys
    .map((key) => `        RES_BY_KEY.put("${key}", R.drawable.ic_lucide_${key});`)
    .join('\n');

  const registryJava = `package com.phoenixdeck.client.ui.theme;

import com.phoenixdeck.client.R;

import java.util.HashMap;
import java.util.Map;

/**
 * Maps OpenTouchBar icon keys to Hugeicons Free VectorDrawable resources.
 * Generated by scripts/generate-android-lucide-icons.mjs — do not edit by hand.
 */
public final class LucideIconRegistry {

    private static final Map<String, Integer> RES_BY_KEY = new HashMap<>();

    static {
${mapEntries}
    }

    private LucideIconRegistry() {
    }

    public static int getDrawableRes(String name) {
        if (name == null || name.isEmpty()) {
            return R.drawable.ic_lucide_circle;
        }
        Integer res = RES_BY_KEY.get(name);
        return res != null ? res : R.drawable.ic_lucide_circle;
    }
}
`;
  fs.writeFileSync(REGISTRY_OUT_PATH, registryJava, 'utf8');
  console.log(`Generated ${uniqueKeys.length} Hugeicons Free VectorDrawables and LucideIconRegistry.java`);
}

main();
