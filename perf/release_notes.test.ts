import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1176 ReleaseNotes: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1176" } });
  await measure(app, "1176 ReleaseNotes mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1176 RELEASENOTES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
