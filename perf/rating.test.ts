import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0054 Rating: lights and dims the pads", async () => {
  const app = await open("../App.tsx", { storage: { page: "0054" } });
  await app.press("0054 RATING");
  await measure(app, "0054 Rating fill", async () => {
    for (let i = 0; i < 4; i++) {
      await app.press("label:5 OF 5 >> nth=0");
      await app.wait(200);
      await app.press("label:1 OF 5 >> nth=0");
      await app.wait(200);
    }
  });
}, 60_000);
