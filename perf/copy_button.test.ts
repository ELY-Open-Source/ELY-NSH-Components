import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0008 CopyButton: copies and turns its glyph", async () => {
  const app = await open("../App.tsx", { storage: { page: "0008" } });
  await app.press("0008 COPYBUTTON");
  await measure(app, "0008 CopyButton copy", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:COPY ORDER ID >> nth=0");
      await app.wait(1400);
    }
  });
}, 60_000);
