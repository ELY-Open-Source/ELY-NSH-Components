import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2147 StoreFront: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2147" } });
  await measure(app, "2147 StoreFront mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2147 STOREFRONT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
