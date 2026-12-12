import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1627 OutsideTemp: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1627" } });
  await measure(app, "1627 OutsideTemp theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
