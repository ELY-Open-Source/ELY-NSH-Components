import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0231 AudioPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0231" } });
  await measure(app, "0231 AudioPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0231 AUDIOPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
