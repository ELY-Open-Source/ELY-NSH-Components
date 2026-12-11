import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0808 LaborProductivity: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0808" } });
  await measure(app, "0808 LaborProductivity mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0808 LABORPRODUCTIVITY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
