import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2165 PriceTag: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2165" } });
  await measure(app, "2165 PriceTag mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2165 PRICETAG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
