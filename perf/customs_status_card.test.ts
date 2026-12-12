import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0711 CustomsStatusCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0711" } });
  await measure(app, "0711 CustomsStatusCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
