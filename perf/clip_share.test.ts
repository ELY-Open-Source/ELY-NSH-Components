import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2004 ClipShare: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2004" } });
  await measure(app, "2004 ClipShare mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2004 CLIPSHARE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
