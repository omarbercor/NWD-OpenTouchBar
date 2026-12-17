/** Renders a white 96x96 transparent PNG from an inline Lucide SVG element for Android API 19+ caching. */
export async function renderLucideSvgToPngBlob(svgEl: SVGSVGElement): Promise<Blob> {
  const clone = svgEl.cloneNode(true) as SVGSVGElement;
  clone.setAttribute('xmlns', 'http://www.w3.org/2000/svg');
  clone.setAttribute('width', '96');
  clone.setAttribute('height', '96');
  clone.setAttribute('stroke', '#FFFFFF');
  clone.setAttribute('color', '#FFFFFF');
  clone.removeAttribute('class');

  const serialized = new XMLSerializer().serializeToString(clone);
  const url = URL.createObjectURL(new Blob([serialized], { type: 'image/svg+xml;charset=utf-8' }));

  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const image = new Image();
      image.onload = () => resolve(image);
      image.onerror = () => reject(new Error('Failed rendering SVG icon'));
      image.src = url;
    });

    const canvas = document.createElement('canvas');
    canvas.width = 96;
    canvas.height = 96;
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('Canvas 2D unavailable');
    ctx.drawImage(img, 0, 0, 96, 96);

    return await new Promise<Blob>((resolve, reject) => {
      canvas.toBlob((blob) => {
        if (blob) resolve(blob);
        else reject(new Error('Failed encoding PNG icon'));
      }, 'image/png');
    });
  } finally {
    URL.revokeObjectURL(url);
  }
}
