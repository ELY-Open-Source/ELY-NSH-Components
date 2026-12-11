import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2036 SuperChat: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2036" } });
  await measure(app, "2036 SuperChat mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2036 SUPERCHAT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
