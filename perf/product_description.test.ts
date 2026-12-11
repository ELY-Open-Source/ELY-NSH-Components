import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0598 ProductDescription: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0598" } });
  await measure(app, "0598 ProductDescription mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0598 PRODUCTDESCRIPTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
