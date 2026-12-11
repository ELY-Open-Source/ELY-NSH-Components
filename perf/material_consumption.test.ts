import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2232 MaterialConsumption: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2232" } });
  await measure(app, "2232 MaterialConsumption mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2232 MATERIALCONSUMPTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
