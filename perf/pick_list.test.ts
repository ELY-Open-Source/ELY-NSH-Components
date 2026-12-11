import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0727 PickList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0727" } });
  await measure(app, "0727 PickList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0727 PICKLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
