import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0646 OrderList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0646" } });
  await measure(app, "0646 OrderList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0646 ORDERLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
