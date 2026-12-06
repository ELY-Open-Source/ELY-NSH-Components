import { describe, open, test } from "nsh/test";

describe("Barcode", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Barcode" } } });
    await app.waitFor("role:image[Reel catalog no.]");
  });

  const phone = (only: string) => ({ platform: "ios" as const, width: 375, height: 815, host: { params: { only } } });

  test("fits a 320 pt phone column in whole-point modules", async () => {
    const app = await open("./media.tsx", phone("BarcodeFit"));
    await app.waitFor("text:code=320x44");
  });

  test("keeps its own width in a wrapper that has none", async () => {
    const app = await open("./media.tsx", phone("BarcodeIntrinsic"));
    await app.waitFor("text:code=528x84");
  });

  test("a code that cannot keep 1 pt modules shows its value as text", async () => {
    const app = await open("./media.tsx", phone("BarcodeLong"));
    await app.waitFor(`text:${"A".repeat(64)}`);
    await app.waitFor("role:group[Probe code]");
    if (app.shows("role:image[Probe code]")) throw new Error("the fallback value is hidden inside an image");
  });
});
