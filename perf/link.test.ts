import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0066 Link: presses the inline link", async () => {
  const app = await open("../App.tsx", { storage: { page: "0066" } });
  await app.press("0066 LINK");
  await measure(app, "0066 Link press", async () => {
    for (let i = 0; i < 6; i++) {
      await app.press("label:hardware reference >> nth=0");
      await app.wait(100);
    }
  });
}, 60_000);
