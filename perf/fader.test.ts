import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0305 Fader: drags the master up and down", async () => {
  const app = await open("../App.tsx", { storage: { page: "0305" } });
  await app.press("0305 FADER");
  await measure(app, "0305 Fader drag", async () => {
    for (let i = 0; i < 6; i++) {
      await app.drag("label:CH 06", { y: -120 });
      await app.drag("label:CH 06", { y: 120 });
    }
  });
}, 60_000);
