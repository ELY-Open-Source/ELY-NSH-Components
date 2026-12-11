import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0350 Goniometer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0350" } });
  await measure(app, "0350 Goniometer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0350 GONIOMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
