import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1849 VideoMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1849" } });
  await measure(app, "1849 VideoMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1849 VIDEOMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
