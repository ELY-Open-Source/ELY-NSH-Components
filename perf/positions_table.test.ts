import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0400 PositionsTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0400" } });
  await measure(app, "0400 PositionsTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0400 POSITIONSTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
