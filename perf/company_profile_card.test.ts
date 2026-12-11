import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0418 CompanyProfileCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0418" } });
  await measure(app, "0418 CompanyProfileCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0418 COMPANYPROFILECARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
