import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2481 SpeedCamera: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2481" } });
  await measure(app, "2481 SpeedCamera mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2481 SPEEDCAMERA");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
