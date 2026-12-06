import { describe, open, test } from "nsh/test";

describe("QrCode", () => {
  test("its demo mounts, named for screen readers", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "QrCode" } } });
    await app.waitFor("role:image[Shared session]");
  });

  test("a matrix that cannot keep 1 pt modules shows its value as text", async () => {
    const app = await open("./media.tsx", { platform: "ios", width: 375, height: 815, host: { params: { only: "QrLong" } } });
    await app.waitFor(`text:https://example.com/${"A".repeat(64)}`);
  });
});
