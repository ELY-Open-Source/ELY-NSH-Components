import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0046 ToggleChip: latches and releases", async () => {
  const app = await open("../App.tsx", { storage: { page: "0046" } });
  await app.press("0046 TOGGLECHIP");
  await measure(app, "0046 ToggleChip latch", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:PHASE >> nth=0");
      await app.press("label:SOLO >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
