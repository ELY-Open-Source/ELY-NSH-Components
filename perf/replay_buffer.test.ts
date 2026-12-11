import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1493 ReplayBuffer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1493" } });
  await measure(app, "1493 ReplayBuffer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1493 REPLAYBUFFER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
