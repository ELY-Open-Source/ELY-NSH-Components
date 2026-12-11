import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0648 OrderDetail: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0648" } });
  await measure(app, "0648 OrderDetail mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0648 ORDERDETAIL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
