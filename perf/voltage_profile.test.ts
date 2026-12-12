import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2304 VoltageProfile: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2304" } });
  await measure(app, "2304 VoltageProfile theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
