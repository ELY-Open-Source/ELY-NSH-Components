import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1809 ScaleBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1809" } });
  await measure(app, "1809 ScaleBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1809 SCALEBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
