import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0957 SeatingChart: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0957" } });
  await measure(app, "0957 SeatingChart mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0957 SEATINGCHART");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
