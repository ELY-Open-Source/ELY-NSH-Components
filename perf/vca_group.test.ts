import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1306 VcaGroup: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1306" } });
  await measure(app, "1306 VcaGroup theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
