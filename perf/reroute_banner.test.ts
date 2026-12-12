import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1649 RerouteBanner: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1649" } });
  await measure(app, "1649 RerouteBanner theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
