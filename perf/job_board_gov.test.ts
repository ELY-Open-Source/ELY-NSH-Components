import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2519 JobBoardGov: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2519" } });
  await measure(app, "2519 JobBoardGov mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2519 JOBBOARDGOV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
