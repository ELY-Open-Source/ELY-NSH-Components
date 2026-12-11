import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0686 ProductListAdmin: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0686" } });
  await measure(app, "0686 ProductListAdmin mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0686 PRODUCTLISTADMIN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
