import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1493 ReplayBuffer: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1493" } });
  await measure(app, "1493 ReplayBuffer theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
