import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2201 InterlockStatus: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2201" } });
  await measure(app, "2201 InterlockStatus mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2201 INTERLOCKSTATUS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
