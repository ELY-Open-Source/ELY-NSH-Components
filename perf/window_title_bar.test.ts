import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0283 WindowTitleBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0283" } });
  await measure(app, "0283 WindowTitleBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0283 WINDOWTITLEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
