import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1791 BoardingPass: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1791" } });
  await measure(app, "1791 BoardingPass mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1791 BOARDINGPASS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
