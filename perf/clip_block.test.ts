import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1276 ClipBlock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1276" } });
  await measure(app, "1276 ClipBlock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1276 CLIPBLOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
