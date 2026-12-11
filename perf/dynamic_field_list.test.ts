import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0137 DynamicFieldList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0137" } });
  await measure(app, "0137 DynamicFieldList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0137 DYNAMICFIELDLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
