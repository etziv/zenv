---
name: rbac
description: "Role-based access control the boss's way: CRUD, menu, page and resource access by permission (any role can be given it), never by role name in code; workflow micro-conditions (status buttons, transitions) may be hardcoded in ONE place. Rules for writing auth code (Laravel policies, Spatie Permission, Filament Shield, Inertia React, Android clients) and an RBAC audit procedure with findings. Load BEFORE writing or reviewing any authorization: policy, gate, canAccess, middleware, seeder of roles/permissions, a button shown by role, or when asked to audit RBAC."
---

# RBAC

The boss's rule (2026-12-01): "akses permission ada yang memang perlu bisa di fleksiblekan, bisa di atur role siapa yang
punya akses, tapi ada juga yang memang langsung hardcode seperti kondisi action button yang muncul; untuk kondisi-kondisi
micro service boleh hardcode, tapi untuk kondisi seperti CRUD bisa sefleksibel diatur untuk peran apa saja." Earlier:
"sistem kita harus rbac jangan menggunakan kondisi nama role di baris code". Lessons from ebphtbv3 and pankon-app.

## 1. The two layers (decide which one every check belongs to)
| Layer | What | How |
|---|---|---|
| **Access (flexible)** | open a menu, page or resource; view list / view one / create / update / delete / restore / export; see a menu item; call an API endpoint | a **permission** checked in code (`$user->can('update_invoice')`, a policy, `canAccess()`, `can:` middleware); roles get permissions only in the matrix (seeder / Role page). No role name in the check |
| **Workflow (may be hardcoded)** | which action button shows for a record's status, who may move status A -> B, sign, approve, a step's micro-condition | written in code, but in **one place** per flow: the status enum or workflow service (`BphtbStatus::allowedRoles()`, `Workflow::canTransition($user, $from, $to)`); views, controllers and policies call that one place, never repeat the list |

Decisive test: "Would the boss ever want to give this to another role from the Role page?" Yes -> permission. No, it is
the shape of the process -> workflow, centralised. When unsure, make it a permission.

Data scope is a third thing, neither layer: WHICH rows a user sees (own records, own bidang, own office). It lives in
query scopes and policy `view`/`update` ownership checks (`created_by === $user->id`), applied on every query, list and
export, and it only narrows: the permission is always checked first.

## 2. Writing auth code (Laravel + Spatie + Shield)
- Every entry point checks: controller actions `$this->authorize()` / `Gate::authorize()` or `can:` middleware, Filament resources via policies, Filament pages via `canAccess()`, Livewire actions re-check on the server, API routes the same. Deny by default: a page or action with no check is a bug.
- Policies check permissions (`$user->can('view_any_invoice')`); business guards in a policy may only narrow after the permission (ownership, record locked after a status), never widen.
- The permission matrix is the single source of truth: one seeder method (`RolePermissionSeeder::matrix()`) assigns permissions to roles; with `syncPermissions()` a grant made by hand in the UI is wiped on the next seed, so permanent changes go in the matrix. A new page/resource gets its permission AND a matrix entry in the same task, plus a test per role.
- Spatie's own rule: "app always checks for `permissions` (as much as possible), not `roles`"; use `can()` / `@can` / `@canany` everywhere ("strongly recommended to always use permission directives"), never `@role` / `@hasrole` / `hasRole()` for access; prefer Laravel's `can:` middleware over `role:`. Use `$user->can()`, not `hasPermissionTo()` (it skips the Gate, so the super-admin rule does not apply). Give users permissions through roles; direct user permissions "rarely".
- Super admin: one mechanism, written in ARCHITECTURE.md, never `hasRole('super_admin')` sprinkled through policies:
  - Full bypass: `Gate::before(fn ($user) => $user->hasRole('super_admin') ? true : null)` (return `null`, never `false`). Laravel then skips the policy entirely: business guards (ownership, status lock) do NOT bind super admin. Shield's `define_via_gate=true` with `intercept_gate='before'` (its default) registers this for you (ebphtbv3); `'after'` gives `Gate::after` semantics, not a bypass.
  - No bypass: super_admin holds every permission explicitly (Shield `define_via_gate=false`, pankon-app); policies bind everyone. Pick this when a business guard must also bind super admin.
  - `Gate::after` only grants when the policy returned `null`; it cannot override a policy's `false` (Laravel docs), so it is not a bypass for permission-checking policies.
- Shield: permissions are per MODEL, so several resources on one model share `view_any`; give each menu its own permission (`menu_kb_awal`) checked in `canViewAny()`. Custom permissions read by code (`custom_permissions` in config, tab enabled) must be listed where the Role page shows them, or saving a role deletes them. Regenerate without overwriting your policies: `shield:generate --ignore-existing-policies` (or `--option=permissions`, used in the deployment playbook); `FilamentShield::prohibitDestructiveCommands($this->app->isProduction())`.
- Spatie cache: resets itself when a role's or permission's assignments change through the package; NOT after direct DB edits (run `php artisan permission:cache-reset`), and flush before seeding. Octane: set `register_octane_reset_listener` to true. Teams share one cache: no global scopes on Role/Permission.
- Clients never decide by role name (UX only; the server re-checks every request): Inertia passes check results as props, `'can' => ['create_user' => $user->can('create', User::class)]` and a `can` array per record, and React shows buttons from them; Android reads `abilities` from the API (`GET /me`, per-record flags).
- Object level (IDOR): access to a type is not access to every row: `view`/`update`/`delete`/download check the specific record (ownership, unit) on every request, including files and documents.
- Role lists go stale silently: a whitelist of role names breaks on every new or renamed role (ebphtbv3's DocumentController 403), and a deny-list fails open (a new role gets in without anyone granting it). So document/resource access is a permission plus the ownership scope; a role list is allowed only as a workflow condition in its one central place.

## 3. RBAC audit (when asked, or before shipping auth changes)
Report in the qa format (Must / Should / Nice, a concrete case each: "user with role X can/cannot do Y"). Steps:
1. Map: roles, permissions (DB or seeder matrix), the super-admin mechanism (`Gate::before`? Shield `define_via_gate`?), every entry point (routes, controllers, Filament resources and pages, Livewire components, API endpoints, jobs triggered by users).
2. Role names in code: search `hasRole`, `hasAnyRole`, `hasAllRoles`, `@role`, `@hasrole`, `role:` middleware, `->roles->contains`, string literals of each role name (`grep` the names from the roles table/seeder) in `app/`, `routes/`, `resources/`. Classify each hit: access check -> **Must fix** (replace with a permission + matrix entry); workflow condition in its one central place -> allowed; workflow condition repeated elsewhere -> **Should fix** (call the central method); seeder/matrix/RoleResource -> allowed (that is where roles get permissions); the one super-admin mechanism named in ARCHITECTURE.md (`Gate::before` with `hasRole('super_admin')`) -> allowed, judged in step 6.
3. Missing guards: every route, controller action, page and resource has a check; a Filament page without `canAccess()`, a controller method without `authorize`, a Livewire action without a server-side check -> **Must fix** with the URL a user could open.
4. Dead and orphan permissions: each permission in the matrix that no code reads (`can('x')`, `cannot`, `@can`/`@canany`, `@haspermission`, `hasPermissionTo`/`checkPermissionTo`, policies, `canAccess`/`canViewAny`, `can:`/`permission:` middleware, Inertia `can` arrays, API abilities; also names built in a loop or by string concatenation) -> Should fix (wire it or remove it); each permission read in code but given to no role -> check it is intended.
5. Data scope: list/index queries, exports, file/document downloads and API lists filter by ownership or unit; IDOR: change the id in the URL as a low-privilege user -> **Must fix** if another user's record opens.
6. Super admin and guards: does the bypass skip a business guard the boss wants for everyone (status lock, ownership)? -> report as a decision to confirm, not a silent fix.
7. Clients: Inertia props / React components / Android code deciding by role name -> Must fix (use abilities).
8. Prove the matrix: a feature test per role for the critical pages and actions (allowed and denied), using the real seeder; `permission:cache-reset` before.
Never change access during an audit; the fixes become a task the boss approves (who gains or loses access is his call).

## Sources
Boss 2026-12-01 (rule above); ebphtbv3 `.brain/notes/proyek/rbac-shield-penuh.md`; pankon-app `.brain` D-017, D-023, G-013,
BRIEF (mobile abilities); `C:/xampp/htdocs/deployment/DEPLOYMENT-PLAYBOOK.md` E18-E19. Official (checked 2026-12-01):
spatie.be/docs/laravel-permission/v8 (best-practices/roles-vs-permissions, basic-usage/{blade-directives,middleware,super-admin},
advanced-usage/{cache,seeding}); laravel.com/docs/13.x/authorization; github.com/bezhanSalleh/filament-shield (4.x for
Filament 4/5, 3.x for Filament 3); inertiajs.com/docs/v3/security/authorization; OWASP Authorization Cheat Sheet.
