import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2034 MemberBenefits: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2034" } });
  await measure(app, "2034 MemberBenefits mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2034 MEMBERBENEFITS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
