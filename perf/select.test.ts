import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0027 Select: opens and chooses", async () => {
  const app = await open("../App.tsx", { storage: { page: "0027" } });
  await app.press("0027 SELECT");
  await measure(app, "0027 Select open and choose", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:OUTPUT DEVICE >> nth=0");
      await app.press("label:PHONES OUT");
      await app.press("label:OUTPUT DEVICE >> nth=0");
      await app.press("label:MAIN OUT 1-2");
      await app.wait(100);
    }
  });
}, 60_000);
