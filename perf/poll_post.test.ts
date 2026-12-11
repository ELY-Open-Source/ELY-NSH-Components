import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1865 PollPost: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1865" } });
  await measure(app, "1865 PollPost mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1865 POLLPOST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
