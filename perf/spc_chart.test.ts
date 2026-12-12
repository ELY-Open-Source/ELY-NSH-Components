import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2242 SpcChart: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2242" } });
  await measure(app, "2242 SpcChart theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
