import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0356 PatchBay: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0356" } });
  await measure(app, "0356 PatchBay theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
