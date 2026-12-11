import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1923 MuteButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1923" } });
  await measure(app, "1923 MuteButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1923 MUTEBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
