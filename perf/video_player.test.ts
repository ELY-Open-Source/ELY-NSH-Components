import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0232 VideoPlayer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0232" } });
  await measure(app, "0232 VideoPlayer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0232 VIDEOPLAYER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
