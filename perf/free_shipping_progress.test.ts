import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0631 FreeShippingProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0631" } });
  await measure(app, "0631 FreeShippingProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0631 FREESHIPPINGPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
