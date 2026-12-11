import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1884 BioSection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1884" } });
  await measure(app, "1884 BioSection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1884 BIOSECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
