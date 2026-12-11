import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2346 HvacContainer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2346" } });
  await measure(app, "2346 HvacContainer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2346 HVACCONTAINER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
