import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0004 ButtonGroup: presses each segment", async () => {
  const app = await open("../App.tsx", { storage: { page: "0004" } });
  await app.press("0004 BUTTONGROUP");
  await measure(app, "0004 ButtonGroup press", async () => {
    for (let i = 0; i < 4; i++) {
      for (const segment of ["CUT", "COPY", "PASTE"]) {
        await app.press(`${segment} >> nth=0`);
      }
      await app.wait(100);
    }
  });
}, 60_000);
