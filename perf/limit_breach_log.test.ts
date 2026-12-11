import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0451 LimitBreachLog: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0451" } });
  await measure(app, "0451 LimitBreachLog mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0451 LIMITBREACHLOG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
