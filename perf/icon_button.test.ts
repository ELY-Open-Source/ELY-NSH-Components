import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0002 IconButton: presses", async () => {
  const app = await open("../App.tsx", { storage: { page: "0002" } });
  await app.press("0002 ICONBUTTON");
  await measure(app, "0002 IconButton press", async () => {
    for (let i = 0; i < 8; i++) {
      await app.press("label:ADD >> nth=0");
      await app.press("label:CREATE NEW");
      await app.wait(100);
    }
  });
}, 60_000);
