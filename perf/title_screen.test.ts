import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2090 TitleScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2090" } });
  await measure(app, "2090 TitleScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2090 TITLESCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
