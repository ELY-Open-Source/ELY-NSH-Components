import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0631 FreeShippingProgress: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0631" } });
  await measure(app, "0631 FreeShippingProgress theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
