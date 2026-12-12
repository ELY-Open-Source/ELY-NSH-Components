import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1570 GasUsage: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1570" } });
  await measure(app, "1570 GasUsage theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
