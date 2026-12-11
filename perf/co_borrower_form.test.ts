import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0568 CoBorrowerForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0568" } });
  await measure(app, "0568 CoBorrowerForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0568 COBORROWERFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
