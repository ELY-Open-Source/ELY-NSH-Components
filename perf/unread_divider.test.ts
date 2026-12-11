import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1861 UnreadDivider: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1861" } });
  await measure(app, "1861 UnreadDivider mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1861 UNREADDIVIDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
