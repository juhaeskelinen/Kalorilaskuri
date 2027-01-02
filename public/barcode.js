// Viivakoodin luku kuvatiedostosta: ensin selaimen oma BarcodeDetector, tarvittaessa html5-qrcode.
window.kalorilaskuriScanBarcode = async function (inputId) {
  const input = document.getElementById(inputId);
  if (!input || !input.files || input.files.length === 0) {
    return "";
  }
  const file = input.files[0];

  if ("BarcodeDetector" in window) {
    try {
      const detector = new window.BarcodeDetector({
        formats: ["ean_13", "ean_8", "upc_a", "upc_e", "code_128"],
      });
      const bitmap = await createImageBitmap(file);
      const barcodes = await detector.detect(bitmap);
      if (barcodes && barcodes.length > 0 && barcodes[0].rawValue) {
        return barcodes[0].rawValue;
      }
    } catch (_) {
      // Jatketaan fallbackiin
    }
  }

  if (!window.Html5Qrcode) {
    await new Promise((resolve, reject) => {
      const s = document.createElement("script");
      s.src = "https://unpkg.com/html5-qrcode@2.3.8/html5-qrcode.min.js";
      s.onload = resolve;
      s.onerror = reject;
      document.head.appendChild(s);
    }).catch(() => {});
  }

  if (window.Html5Qrcode) {
    const tmpId = "qr-tmp-reader";
    let tmp = document.getElementById(tmpId);
    if (!tmp) {
      tmp = document.createElement("div");
      tmp.id = tmpId;
      tmp.style.display = "none";
      document.body.appendChild(tmp);
    }
    try {
      const scanner = new window.Html5Qrcode(tmpId);
      const result = await scanner.scanFile(file, false);
      scanner.clear();
      return result || "";
    } catch (_) {
      return "";
    }
  }

  return "";
};
