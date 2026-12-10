// Generated from the API's Rust types (crates/api/src/contract, ADR-036): do not edit.
// Regenerate with `pnpm contract`.

/**
 * Body of `PUT /approval-delegation`: declares, or replaces, the reader's
 * absence.
 */
export type Absence = {
/**
 * The colleague who stands in.
 */
delegateId: string,
/**
 * ISO 8601; absent, from now.
 */
startsAt?: string,
/**
 * ISO 8601, at most 90 days after the start.
 */
endsAt: string, };

/**
 * Answer of `PUT` (body `Absence`) and `DELETE /admin/users/{id}/absence`.
 */
export type AbsenceRecorded = {
/**
 * Whether the collaborator was told by e-mail: not without a relay, nor
 * when sending failed.
 */
notified: boolean, };

/**
 * Body of `POST /admin/users/{id}/erasure`: the account's address, typed
 * again by the administrator.
 */
export type AccountErasure = { confirmEmail: string, };

/**
 * A gateway of the company, and the person's identity there.
 */
export type AccountGatewayView = { gatewayId: string,
/**
 * `slack`, `telegram` or `teams`.
 */
type: string, name: string,
/**
 * Slack's workspace, the Telegram bot's username, or the Teams bot's
 * Microsoft Entra directory.
 */
workspaceName: string,
/**
 * A link may be made: the gateway is enabled and the person may talk
 * with the agent. Otherwise their identity stays theirs to remove.
 */
available: boolean, linked: GatewayIdentity | null,
/**
 * A Telegram link under way: a code asked for, unexpired.
 */
pending: GatewayLinkPending | null, };

/**
 * `GET /account/gateways`.
 */
export type AccountGateways = { gateways: Array<AccountGatewayView>, };

/**
 * `POST /account/links/{connectorId}`: where the browser goes to sign in
 * and grant access.
 */
export type AccountLinkStart = { redirectUrl: string, };

/**
 * A connector the person may link an account at, or has one at.
 */
export type AccountLinkView = { connectorId: string, name: string,
/**
 * `microsoft365` or `google_workspace`.
 */
type: string,
/**
 * A link may start: the connector is enabled and the person may use
 * the company's connectors. Otherwise their link stays theirs to remove.
 */
available: boolean,
/**
 * Its tools may send e-mail and create events, each validated: a
 * link asks those permissions too (ADR-119, ADR-120).
 */
writeTools: boolean,
/**
 * The provider revokes the grant when the platform lets go of the
 * link (Google); otherwise it stays there until withdrawn there
 * (Microsoft, ADR-194).
 */
revokesGrants: boolean, linked: LinkedAccount | null, };

/**
 * `GET /account/links`.
 */
export type AccountLinks = { connectors: Array<AccountLinkView>, };

/**
 * `GET /account/mail`.
 */
export type AccountMail = {
/**
 * The company's standard mail, if the person may link an account
 * there or linked one.
 */
mail: MailAccountView | null, };

export type AccountStatus = "active" | "invited" | "disabled";

/**
 * Body of `PATCH /admin/users/{id}`: only the fields sent change.
 */
export type AccountUpdate = { displayName?: string,
/**
 * `null` or blank clears it.
 */
jobTitle?: string | null,
/**
 * `null`: no primary unit.
 */
orgUnitId?: string | null, clearance?: Sensitivity, status?: StatusChange,
/**
 * Replaces every attribute; `{}` removes them all.
 */
attributes?: Record<string, unknown>, };

/**
 * Who works a run: the agent the user talks to, or one of its sub-agents
 * (ADR-098).
 */
export type AgentProfile = "main" | "research" | "analysis" | "planning" | "quality";

/**
 * An action of the agent waiting for (or given) a human decision.
 */
export type Approval = { id: string, runId: string, toolName: string, actionSummary: string,
/**
 * The validated input, executed as is once approved.
 */
payload: unknown, risk: ToolRisk, reason: string, status: string, decisionComment: string | null, createdAt: string, decidedAt: string | null,
/**
 * After it, nobody may decide it any more.
 */
expiresAt: string | null,
/**
 * Whom the agent acts for.
 */
requestedFor: ApprovalPerson,
/**
 * Who decides it: whom the agent acts for, or the manager named when it
 * was made (ADR-059); `null` once that manager's account is gone.
 */
approver: ApprovalPerson | null, decidedBy: ApprovalPerson | null,
/**
 * Whether the reader may decide it now: approve or refuse it.
 */
canDecide: boolean,
/**
 * Whether the reader may withdraw it now: made for them, a manager
 * decides it (ADR-059). Withdrawn, it is refused.
 */
canWithdraw: boolean, };

/**
 * `POST /approvals/{id}/decision`.
 */
export type ApprovalDecided = { approval: Approval,
/**
 * True when this decision was the run's last one awaited: the run resumes.
 */
resumed: boolean, };

/**
 * `GET /approval-delegation`.
 */
export type ApprovalDelegations = {
/**
 * The reader's absence, declared and not ended: who stands in for them.
 */
own: Delegation | null,
/**
 * The absences the reader covers, under way or to come.
 */
standingInFor: Array<Delegation>,
/**
 * Whom the reader may name, by name: active colleagues holding
 * `approval:decide` on a unit or the company (ADR-073). Empty unless
 * the reader holds it too.
 */
candidates: Array<ApprovalPerson>, };

/**
 * `GET /approvals`.
 */
export type ApprovalList = { approvals: Array<Approval>,
/**
 * When older ones were left out, how many are listed at most: the
 * most recent ones (ADR-238).
 */
cutAt: number | null, };

/**
 * Someone a request names.
 */
export type ApprovalPerson = { id: string, displayName: string, };

export type ApprovalRequestedEvent = { approvalId: string, toolName: string, actionSummary: string, risk: ToolRisk, };

export type ApprovalResolvedEvent = { approvalId: string, approved: boolean, };

/**
 * Body of `PUT /admin/approval-routing`: replaces the risks.
 */
export type ApprovalRoutingUpdate = { managerRisks: Array<ToolRisk>, };

/**
 * `GET /admin/approval-routing`.
 */
export type ApprovalRoutingView = {
/**
 * Empty: whom the agent acts for validates every action, as before.
 */
managerRisks: Array<ToolRisk>,
/**
 * Whether a manager is e-mailed when a request awaits them: only when
 * the operator configured a mail relay (ADR-060).
 */
notifiesByEmail: boolean, };

/**
 * Body of `POST /approvals/{id}/decision`.
 */
export type ApprovalVerdict = { approved: boolean, comment?: string, };

/**
 * A role held by an account.
 */
export type Assignment = { id: string, roleId: string, roleName: string, scope: AssignmentScope,
/**
 * Role and scope, readable.
 */
label: string, expiresAt: string | null,
/**
 * The group of the identity provider that gives it (ADR-259): it is
 * not revoked on its own, it goes with the group's role.
 */
scimGroupId: string | null, };

/**
 * Where a role applies.
 */
export type AssignmentScope = { "type": "tenant", } | { "type": "org_unit", orgUnitId: string, includeDescendants: boolean, } | { "type": "self", };

export type AssistantDelta = { text: string, };

export type AssistantMessage = { text: string,
/**
 * The answer, rather than a note written between tool calls.
 */
final: boolean, };

export type AssistantStatus = { name: string,
/**
 * Whether the company's runs have a model provider they can use.
 */
available: boolean, };

/**
 * A file joined, unsent: to send with a message within a day.
 */
export type AttachmentJoined = { attachment: MessageAttachment, };

/**
 * `POST /attachments?name=…`, the file as body: its name.
 */
export type AttachmentUpload = { name: string, };

export type AuditActor = "user" | "agent" | "system";

/**
 * An anchor given, and what the chain holds at its place.
 */
export type AuditAnchorCheck = { place: number, seal: string, found: AuditAnchorFound, };

/**
 * What the chain holds at an anchor's place.
 */
export type AuditAnchorFound = "held" | "differs" | "missing" | "purged";

/**
 * Where the chain breaks.
 */
export type AuditChainBreak = { "kind": "missing", from: number, to: number, } | { "kind": "altered", place: number, entryId: number, };

/**
 * Body of `POST /admin/audit/verifications`.
 */
export type AuditChainCheck = {
/**
 * Anchors kept outside the platform, as the verification shows them
 * or the sealing logs them: `<company>:<place>:<seal>`, the company by
 * its identifier or its slug.
 */
anchors: Array<string>, };

/**
 * A place of the chain and its seal, with the anchor that keeps it.
 */
export type AuditChainPlace = { place: number,
/**
 * In hexadecimal.
 */
seal: string,
/**
 * `<company>:<place>:<seal>`, the company by its identifier.
 */
anchor: string, };

/**
 * `POST /admin/audit/verifications`.
 */
export type AuditChainVerification = {
/**
 * Whether the chain breaks nowhere and holds every anchor given.
 */
holds: boolean,
/**
 * Entries whose seal holds.
 */
verified: number,
/**
 * Entries not sealed yet: sealed within a minute or so.
 */
unsealed: number,
/**
 * The last sealed place: the anchor to keep.
 */
last: AuditChainPlace | null,
/**
 * The chain's first place: after 1 once the entries five years old
 * went (ADR-198).
 */
firstPlace: number,
/**
 * The places deleted with them, in all.
 */
purged: number,
/**
 * Every break: each altered entry, each missing place.
 */
broken: number,
/**
 * The first breaks.
 */
breaks: Array<AuditChainBreak>,
/**
 * In the order they were given.
 */
anchors: Array<AuditAnchorCheck>, verifiedAt: string, };

/**
 * One entry of the audit trail. It names what changed, never a secret or
 * a message's content.
 */
export type AuditEntry = { id: number, occurredAt: string, actorType: AuditActor, actorUserId: string | null, onBehalfOfUserId: string | null, runId: string | null, action: string, resourceType: string | null, resourceId: string | null, outcome: AuditOutcome, reason: string | null, metadata: Record<string, unknown>, };

/**
 * `GET /audit/export`: the company, its entries after the place asked, and
 * whether more follow the last one.
 */
export type AuditExport = { company: string, entries: Array<ExportedAuditEntry>, more: boolean, };

/**
 * `GET /admin/audit/export-tokens`: the company's tokens, whether this
 * server seals the audit log, without which nothing is exported, the
 * address the SIEM reads, and the limits a new token meets.
 */
export type AuditExportTokens = { tokens: Array<BearerTokenView>, sealing: boolean, exportUrl: string,
/**
 * The tokens a company may keep.
 */
maxTokens: number,
/**
 * The longest name a token takes, in characters.
 */
nameLength: number, };

/**
 * `GET /admin/audit`, newest first.
 */
export type AuditLog = { entries: Array<AuditEntry>, };

export type AuditOutcome = "success" | "denied" | "failure";

/**
 * `GET /auth/options`: what the sign-in page may offer.
 */
export type AuthOptions = {
/**
 * An e-mail relay is configured: "forgotten password" can send a link.
 */
passwordReset: boolean, };

/**
 * What the agent may do on its own in a request: what the autonomy
 * policy decides once the rights allow a tool.
 */
export type AutonomyLevel = "read_only" | "propose" | "execute_with_approval" | "autonomous_limited";

/**
 * Body of `PUT /admin/autonomy`: one of the offered levels.
 */
export type AutonomyUpdate = { level: AutonomyLevel, };

/**
 * `GET /admin/autonomy`.
 */
export type AutonomyView = {
/**
 * The level the company's requests start at.
 */
level: AutonomyLevel,
/**
 * The levels an administrator may choose, from the most restricted.
 */
offered: Array<AutonomyLevel>, };

/**
 * A token made, and its secret, shown this once.
 */
export type BearerTokenCreated = { token: BearerTokenView, secret: string, };

/**
 * A token as listed: never its secret.
 */
export type BearerTokenView = { id: string, name: string, createdBy: string | null, createdAt: string, lastUsedAt: string | null, };

export type BrandImageView = {
/**
 * Changes with the image: its address carries it (`?v=`).
 */
version: string, mediaType: string, };

/**
 * Colours as `#rrggbb`, named as the interface's tokens.
 */
export type BrandPalette = { accent: string, accentFg: string, accentSoft: string, };

/**
 * `GET /brand`.
 */
export type BrandView = {
/**
 * The tab, the sign-in, the sidebar.
 */
productName: string,
/**
 * The conversations.
 */
assistantName: string,
/**
 * The start of the names of the files people download (`mimorya`).
 */
filePrefix: string,
/**
 * Served at `/brand/logo`, if the installation gives one.
 */
logo: BrandImageView | null,
/**
 * Served at `/brand/favicon`.
 */
favicon: BrandImageView | null,
/**
 * The accent of each scheme the installation sets; the interface's own
 * for the other.
 */
light: BrandPalette | null, dark: BrandPalette | null, };

/**
 * As `skill_evaluations::CaseOutcome` stores it.
 */
export type CaseOutcomeView = "passed" | "failed" | "error";

export type CaseResultView = { outcome: CaseOutcomeView,
/**
 * Whether the agent loaded the version played.
 */
skillLoaded: boolean,
/**
 * Why no answer was judged, in the platform's words.
 */
error: string | null,
/**
 * Shown to whom the evaluation ran for only, as the next two.
 */
answer: string | null, issues: Array<string> | null, tools: Array<ToolCallView> | null, };

/**
 * An application of the catalogue.
 */
export type CatalogApplication = { key: string, name: string, publisher: string, category: CatalogApplicationCategory, categoryLabel: string, summary: string,
/**
 * The publisher's MCP server.
 */
url: string, authorization: CatalogApplicationAuthorization,
/**
 * Whether each person authorizes it with their own account, rather
 * than the company once.
 */
perPerson: boolean,
/**
 * What the administrator does at the publisher first, if anything.
 */
steps: string | null,
/**
 * What the company must have or allow at the publisher first, if
 * anything.
 */
note: string | null,
/**
 * The publisher's page about its server.
 */
documentation: string,
/**
 * The company's connector added from it, if it was.
 */
added: string | null, };

/**
 * How a company authorizes an application's server.
 */
export type CatalogApplicationAuthorization = "registered" | "client" | "token";

/**
 * What the application is used for, as the catalogue groups them.
 */
export type CatalogApplicationCategory = "project_management" | "knowledge" | "customer_relations" | "payments" | "commerce" | "files" | "development" | "automation";

/**
 * What `POST /admin/connector-catalog/additions` answers.
 */
export type CatalogConnectorAdded = {
/**
 * The connector added.
 */
id: string,
/**
 * Its OAuth as declared, ready to authorize.
 */
oauth: McpOAuth | null,
/**
 * Why the publisher's server refused the declaration, the connector
 * kept: it is declared again from its card.
 */
problem: string | null, };

/**
 * Body of `POST /admin/connector-catalog/additions`: the application
 * `key` added, with what its authorization asks the administrator to type.
 */
export type CatalogConnectorAddition = { key: string,
/**
 * For an application authorized by a token.
 */
token?: string,
/**
 * For an application authorized with a client created at the
 * publisher.
 */
clientId?: string,
/**
 * Absent or blank: a public client.
 */
clientSecret?: string, };

/**
 * The company's skill bearing a catalogue skill's name.
 */
export type CatalogHeldSkill = { skillId: string, status: SkillStatus,
/**
 * Added from this pack; `false` when the company wrote a skill of
 * that name itself.
 */
fromCatalog: boolean,
/**
 * The newest version of the catalogue the company took (ADR-235); a
 * newer one is offered while it is below the catalogue's.
 */
catalogVersion: number | null,
/**
 * The company's version written from the catalogue's current one, a
 * draft still to activate.
 */
preparedVersion: number | null,
/**
 * Its active version is the company's own writing, not the
 * catalogue's: a newer version of the catalogue leaves its changes out.
 */
changedActive: boolean, };

/**
 * A pack of the catalogue: skills written for a trade.
 */
export type CatalogPackView = { key: string, title: string, description: string, skills: Array<CatalogSkillView>, };

/**
 * A skill of a pack, as the company would get it.
 */
export type CatalogSkillView = { name: string, description: string,
/**
 * The catalogue's version of the skill.
 */
version: number,
/**
 * A request it covers, as a person would make it.
 */
suggestion: string, qualityCriteria: Array<string>,
/**
 * How many evaluation cases come with it.
 */
cases: number,
/**
 * Whether it asks for the company's escalation model (ADR-207).
 */
modelEscalation: boolean,
/**
 * The time one use is estimated to save, in minutes (ADR-245).
 */
minutesSaved: number | null,
/**
 * The company's skill of that name, when it has one.
 */
held: CatalogHeldSkill | null, };

/**
 * A source the agent's answer relies on: an identifier returned by a tool.
 */
export type Citation = { type: string, id: string, label?: string, };

/**
 * `GET /admin/users/{id}/absence`.
 */
export type CollaboratorAbsence = {
/**
 * Declared and not ended, by the collaborator or an administrator.
 */
absence: Delegation | null,
/**
 * Whom the administrator may name: the collaborator's active
 * colleagues holding `approval:decide` on a unit or the company.
 */
candidates: Array<ApprovalPerson>, };

/**
 * An attribute a condition can read.
 */
export type ConditionAttribute = {
/**
 * e.g. `subject.attributes.contractType`.
 */
path: string, label: string, };

/**
 * `GET /admin/connector-catalog`.
 */
export type ConnectorCatalog = { applications: Array<CatalogApplication>,
/**
 * The platform's return address, which a client created at a
 * publisher must accept.
 */
oauthRedirectUri: string,
/**
 * Whether the server can seal a token, a secret or an authorization
 * (`MIMORYA_MASTER_KEY`): without it, no application can be added.
 */
secretsAvailable: boolean, };

export type ConnectorStatus = "untested" | "ok" | "error" | "disabled";

/**
 * `POST /admin/connectors/{id}/test`, and `POST /admin/connectors/trial`
 * for a server not saved yet (ADR-050).
 */
export type ConnectorTest = { ok: boolean, tools: Array<TestedTool>,
/**
 * Why it could not start (without the token).
 */
error: string | null, };

/**
 * Body of `POST /admin/connectors/trial`: an MCP server tried before it is
 * saved, with the token typed in the form (ADR-050). Checked as when it is
 * added; nothing is stored.
 */
export type ConnectorTrial = { prefix: string, url: string,
/**
 * Absent or blank: none.
 */
token?: string, };

/**
 * A kind of connector the platform provides.
 */
export type ConnectorType = { type: string, name: string, description: string,
/**
 * Serves fictitious data, labelled as such.
 */
demo: boolean, };

/**
 * Body of `PATCH /admin/connectors/{id}`: only the fields sent change.
 */
export type ConnectorUpdate = { name?: string, enabled?: boolean, url?: string,
/**
 * A text replaces the token, `null` or blank removes it.
 */
token?: string | null,
/**
 * Replaces every tool's policy.
 */
toolPolicies?: { [key in string]: ToolPolicyChange },
/**
 * A REST API's: a text names the header its token goes in, `null` or
 * blank sends it as `Authorization: Bearer` (ADR-112).
 */
tokenHeader?: string | null,
/**
 * A REST API's: replaces every operation (ADR-112).
 */
operations?: Array<RestOperation>,
/**
 * A Microsoft 365 application's, a Google Workspace client's or the
 * standard mail's: whether its tools may send e-mail and create events
 * (ADR-119, ADR-123, ADR-205).
 */
writeTools?: boolean,
/**
 * The standard mail's IMAP server (ADR-205).
 */
imap?: MailImapServer,
/**
 * The standard mail's SMTP server (ADR-205).
 */
smtp?: MailSmtpServer,
/**
 * The standard mail's CalDAV agenda: a text replaces its address,
 * `null` or blank removes it (ADR-205).
 */
caldav?: string | null,
/**
 * The standard mail's: how many linked accounts the administrator
 * agreed to let go, should its servers move to another host. A change
 * that would let go of more is refused, saying how many (ADR-205).
 */
mailAccountsLetGo?: number, };

export type ConnectorView = { id: string, type: string, name: string, enabled: boolean, status: ConnectorStatus, lastError: string | null,
/**
 * As stored: a policy runs cannot read makes the connector unavailable,
 * with `lastError` saying so, rather than hiding it here.
 */
toolPolicies: Record<string, ToolPolicy>, mcp: McpEndpoint | null, rest: RestApi | null,
/**
 * A company's Microsoft 365 application (ADR-116).
 */
microsoft365: Microsoft365App | null,
/**
 * A company's Google Workspace client (ADR-121).
 */
googleWorkspace: GoogleWorkspaceApp | null,
/**
 * A company's standard mail (ADR-205).
 */
mailServer: MailServerView | null,
/**
 * An MCP server whose OAuth declaration can no longer be read: it is
 * withdrawn (`DELETE …/oauth`) before anything else changes (ADR-171).
 */
oauthUnreadable: boolean, updatedAt: string, };

/**
 * `GET /admin/connectors`.
 */
export type Connectors = { instances: Array<ConnectorView>, types: Array<ConnectorType>, permissions: Array<DelegablePermission>, risks: Array<ToolRisk>,
/**
 * The server can seal tokens (`MIMORYA_MASTER_KEY`).
 */
secretsAvailable: boolean,
/**
 * The operator lets connectors reach its private network (private deployment).
 */
allowPrivateNetwork: boolean,
/**
 * Where an MCP server's authorization server sends the browser back:
 * the address to register for the client before declaring it (ADR-171).
 */
oauthRedirectUri: string, };

/**
 * Connectors of the company in reach of the user that could not start:
 * their tools are missing from the run (ADR-048).
 */
export type ConnectorsUnavailable = {
/**
 * Their names, as the administration shows them.
 */
connectors: Array<string>,
/**
 * Those of them each person authorizes for themself and the user has
 * not: to authorize in their account (ADR-174). Absent when none.
 */
toAuthorize?: Array<string>, };

/**
 * The controller's contact details, as its operator recorded them
 * (ADR-244, ADR-255).
 */
export type ControllerContactView = { legalName: string, address: string, contact: string,
/**
 * Its representative in the Union, if it has one.
 */
representative: string | null,
/**
 * Its data protection officer, if it designated one.
 */
protectionOfficer: string | null, };

/**
 * Body of `PATCH /conversations/{id}`.
 */
export type ConversationChanges = { title?: string, archived?: boolean, };

/**
 * `POST /conversations`.
 */
export type ConversationCreated = { conversation: ConversationSummary, };

/**
 * `GET /conversations/{id}`.
 */
export type ConversationDetail = { conversation: ConversationSummary,
/**
 * Its most recent messages, oldest first.
 */
messages: Array<Message>,
/**
 * How many earlier messages are not among them (ADR-238).
 */
messagesLeftOut: number, runs: Array<RunRef>,
/**
 * The summary of its earlier messages, once there is one (ADR-145).
 */
historySummary: HistorySummary | null,
/**
 * The instant before which the retention deleted its messages, once it
 * deleted some (ADR-256).
 */
messagesPurgedBefore: string | null,
/**
 * Its requests listed that came to their end, which the person may
 * say saved them time, with their answer (ADR-245).
 */
feedback: Array<RequestFeedback>, };

/**
 * `GET /conversations`.
 */
export type ConversationList = { conversations: Array<ConversationSummary>,
/**
 * When older ones were left out, how many are listed at most: the
 * most recent ones (ADR-238).
 */
cutAt: number | null, };

export type ConversationSummary = { id: string, title: string, updatedAt: string,
/**
 * The service it is held in, `slack` (a thread, ADR-127) or
 * `telegram` (its author's private chat with the bot, until a new
 * conversation is opened there, ADR-135): its author's messages there
 * follow it, and are answered there.
 */
gateway: string | null,
/**
 * Archived by its owner: listed apart, until restored.
 */
archived: boolean, };

/**
 * A resource created (`201`): its identifier.
 */
export type Created = { id: string, };

/**
 * Body of `POST /auth/login`.
 */
export type Credentials = { email: string, password: string, };

/**
 * A payment of the prepaid credit, as the operator recorded it.
 */
export type CreditPayment = { amountMicros: number,
/**
 * The invoice it was paid against.
 */
reference: string, recordedAt: string, };

export type DecisionEngineChoice = "mainModel" | "jev";

export type DecisionModeChoice = "off" | "observe" | "active";

/**
 * Body of `PUT /admin/decisions`.
 */
export type DecisionSettingsUpdate = { engine: DecisionEngineChoice,
/**
 * A new key to TypeSafe's API; the stored one kept when absent.
 */
jevApiKey?: string, usages: Array<DecisionUsageUpdate>, };

/**
 * `GET /admin/decisions`.
 */
export type DecisionSettingsView = {
/**
 * The engine chosen: the main model without a choice.
 */
engine: DecisionEngineChoice,
/**
 * Whether the operator opened Jev, and why not otherwise (in French).
 */
jevAvailable: boolean, jevReason: string | null,
/**
 * The version of Jev the operator pins.
 */
jevModel: string, hasJevKey: boolean,
/**
 * Why the engine chosen cannot decide now (in French): decisions go to
 * the main model meanwhile.
 */
problem: string | null,
/**
 * The model of the company's runs, if it has one.
 */
mainModel: string | null, usages: Array<DecisionUsageView>, updatedAt: string | null, };

/**
 * `POST /admin/decisions/test`: the engine chosen asked a fixed question.
 */
export type DecisionTestResult = { engine: DecisionEngineChoice, model: string, latencyMs: number,
/**
 * The probability of yes to the test's question.
 */
yes: number, };

export type DecisionUsageKey = "modelRouting" | "skillChoice" | "memoryGuard" | "documentLabels" | "actionGuard" | "injectionDetection" | "mailTriage";

export type DecisionUsageUpdate = { key: DecisionUsageKey, mode: DecisionModeChoice, threshold: number, };

export type DecisionUsageView = { key: DecisionUsageKey, label: string,
/**
 * Whether its step is delivered: otherwise it may only be off.
 */
available: boolean, mode: DecisionModeChoice, threshold: number, };

/**
 * A permission a tool may require: one an agent can hold.
 */
export type DelegablePermission = { permission: string, label: string, };

/**
 * An absence: from when until when the delegate stands in for the absent
 * person, deciding what they hold `approval:decide` for.
 */
export type Delegation = { absent: ApprovalPerson, delegate: ApprovalPerson, startsAt: string, endsAt: string,
/**
 * The administrator who declared it on the absent person's behalf
 * (ADR-078); `null` when they declared it themselves.
 */
declaredBy: ApprovalPerson | null, };

export type DeliveryOutcome = "started" | "limited" | "refused" | "failed";

/**
 * `GET /admin/users`.
 */
export type Directory = { users: Array<DirectoryUser>, canManage: DirectoryRights,
/**
 * Invitations and reset links go by e-mail.
 */
emailEnabled: boolean, };

/**
 * Account and role management, and the erasure of a disabled account
 * (ADR-189), each requiring its permission company-wide.
 */
export type DirectoryRights = { users: boolean, roles: boolean, erase: boolean, };

export type DirectoryUser = { id: string, displayName: string, jobTitle: string | null, status: AccountStatus,
/**
 * Its primary unit, as a path from the root.
 */
orgUnit: string | null,
/**
 * To account or role managers, and that of a disabled account to who
 * erases accounts (ADR-190).
 */
email?: string, lastLoginAt?: string | null, orgUnitId?: string | null, clearance?: Sensitivity,
/**
 * To account managers only: read by access policies as
 * `subject.attributes.*` (ADR-023).
 */
attributes?: Record<string, unknown>,
/**
 * To account managers only: when the pending invitation link expires.
 */
invitationExpiresAt?: string | null,
/**
 * To account managers only: whether its second factor is on, which
 * they may reset (ADR-202).
 */
secondFactor?: boolean,
/**
 * To role managers only.
 */
grants?: Array<string>, assignments?: Array<Assignment>,
/**
 * To who erases accounts only: whether the account may be erased at
 * all, as the domain says it (ADR-190).
 */
erasable?: boolean, };

/**
 * A document deposited: its identifier and the passages its text gave.
 */
export type DocumentCreated = { id: string, pageCount: number | null, passages: number, };

export type DocumentItem = { id: string, title: string, fileName: string, kind: DocumentKind, scope: DocumentScope, orgUnitId: string | null,
/**
 * Name of the unit whose space it is in.
 */
orgUnit: string | null, sensitivity: Sensitivity, byteSize: number,
/**
 * Its pages, for a PDF.
 */
pageCount: number | null,
/**
 * When it was first deposited.
 */
createdAt: string,
/**
 * Its file's version: 1 as deposited, one more at each replacement.
 */
version: number,
/**
 * When its file was last replaced, if it was.
 */
replacedAt: string | null,
/**
 * The reader may replace or delete it: `document:write` over its space,
 * at its sensitivity.
 */
canWrite: boolean,
/**
 * Its type, once a person set it (ADR-213, D4).
 */
documentType: DocumentType | null,
/**
 * What its classification leaves for the reader, who may write it.
 */
labelProposal: DocumentLabelProposal | null, };

/**
 * The kind of a deposited file.
 */
export type DocumentKind = "pdf" | "docx" | "markdown" | "text";

/**
 * What a classification leaves for a person who may write the document,
 * for its version `version`: a type and a looser level proposed, or the
 * level it held before the decision raised it.
 */
export type DocumentLabelProposal = { version: number, documentType: DocumentType | null, sensitivity: Sensitivity | null, raisedFrom: Sensitivity | null, };

/**
 * `PUT /documents/{id}/labels`: its type (none to clear it) and its level,
 * set by a person who may write it at its level and at the new one, at the
 * version they saw; what the classification proposed is dropped.
 */
export type DocumentLabelsUpdate = { version: number, documentType: DocumentType | null, sensitivity: Sensitivity, };

/**
 * `GET /documents`.
 */
export type DocumentList = {
/**
 * The latest documents read, a bounded number of them.
 */
documents: Array<DocumentItem>,
/**
 * Older documents are read too, beyond those listed.
 */
truncated: boolean,
/**
 * Where the reader may deposit.
 */
spaces: Array<DocumentSpaceOption>, quota: DocumentQuota | null,
/**
 * The largest file a deposit takes, in bytes (ADR-095).
 */
maxFileBytes: number, };

/**
 * `POST /documents/{id}/proposal/dismiss`: what the classification of the
 * version `version` proposed, dropped, the document left as it is.
 */
export type DocumentProposalDismissal = { version: number, };

/**
 * The company's documents held, against its quota: shown to those who
 * deposit.
 */
export type DocumentQuota = { usedBytes: number, quotaBytes: number, };

/**
 * A document replaced: its new version and the passages its text gave.
 */
export type DocumentReplaced = { version: number, pageCount: number | null, passages: number, };

/**
 * `PUT /documents/{id}/file?name=…&version=…`, the new file as body: its
 * name, and the version it replaces, the one the reader last saw; refused
 * if the document has been replaced since.
 */
export type DocumentReplacement = { name: string, version: number, };

/**
 * Whose space a document is in.
 */
export type DocumentScope = "tenant" | "org_unit";

/**
 * A space the reader may deposit into: the company's (no unit) or a unit's.
 */
export type DocumentSpaceOption = { unitId: string | null, name: string, };

/**
 * A document's type.
 */
export type DocumentType = "contract" | "invoice" | "quote" | "procedure" | "minutes" | "report" | "letter" | "technical_sheet" | "other";

/**
 * `POST /documents?name=…&unitId=…&sensitivity=…`, the file as body: its
 * name, the unit whose space receives it (the company's without one), its
 * sensitivity (`internal` without one).
 */
export type DocumentUpload = { name: string, unitId?: string, sensitivity?: Sensitivity, };

/**
 * Body of `POST /admin/identity-providers/domain-proofs`: the domain whose
 * record the company published, to read now.
 */
export type DomainProofRequest = { domain: string, };

/**
 * A domain the company's providers cover.
 */
export type DomainProofView = { domain: string,
/**
 * The TXT record to publish in the domain's DNS: where, and its value.
 */
recordName: string, recordValue: string,
/**
 * When the company last proved it; absent: never.
 */
verifiedAt: string | null, };

/**
 * A change done, with nothing else to return.
 */
export type Done = { ok: boolean, };

/**
 * Body of `PUT /admin/embedding`: the company's embedding model.
 */
export type EmbeddingChoice = { provider: string,
/**
 * Absent or blank: the provider's default model.
 */
model?: string, baseUrl?: string,
/**
 * Absent: the provider's starting value.
 */
minSimilarity?: number,
/**
 * Absent: the stored key is kept (same endpoint only).
 */
apiKey?: string, };

/**
 * A kind of embedding provider a company may choose.
 */
export type EmbeddingKind = { kind: string, requiresKey: boolean,
/**
 * Served at an endpoint the operator lists.
 */
listedEndpoint: boolean, defaultModel: string | null,
/**
 * Where to start the closeness a memory needs, for this kind.
 */
defaultMinSimilarity: number, };

/**
 * The company's embedding model.
 */
export type EmbeddingSettingsView = { provider: string, model: string, baseUrl: string | null, minSimilarity: number, keyStored: boolean,
/**
 * The stored configuration can serve (key readable, endpoint still listed…).
 */
usable: boolean,
/**
 * Why it cannot, when it cannot (French).
 */
problem: string | null,
/**
 * Active memories with a vector of this model.
 */
embedded: number,
/**
 * Active memories.
 */
memories: number,
/**
 * Document passages with a vector of this model (ADR-096).
 */
embeddedPassages: number,
/**
 * Document passages.
 */
passages: number,
/**
 * Why the last indexing failed, until one succeeds (French).
 */
indexingError: string | null, updatedAt: string, };

/**
 * `POST /admin/embedding/test`.
 */
export type EmbeddingTestResult = { ok: boolean, provider: string, model: string,
/**
 * The provider's refusal, as shown to users (never the key).
 */
error: string | null, };

/**
 * `GET /admin/embedding`.
 */
export type EmbeddingView = {
/**
 * The server can seal keys (`MIMORYA_MASTER_KEY`).
 */
secretsAvailable: boolean,
/**
 * `None`: the company's memory is searched by its words only.
 */
settings: EmbeddingSettingsView | null, providers: Array<EmbeddingKind>,
/**
 * Endpoints the operator lists for self-hosted servers.
 */
endpoints: Array<string>, };

/**
 * Where a permission is checked so far.
 */
export type Enforcement = "not_yet" | "holder" | "per_resource";

/**
 * `POST /admin/users/{id}/erasure`: what the account took with it.
 */
export type ErasedAccount = { conversations: number, messages: number, memories: number, runs: number, };

/**
 * The body of every error response.
 */
export type ErrorBody = { error: ErrorDetail, };

export type ErrorDetail = { code: ErrorKind, message: string,
/**
 * What the client may need beyond the message: the invalid fields
 * (`{ issues: [{ path, message }] }`), or why access is held back
 * (`{ reason: "password_change_required" }`).
 */
details?: unknown, };

export type ErrorKind = "validation" | "unauthenticated" | "forbidden" | "not_found" | "conflict" | "budget_exceeded" | "unavailable" | "request" | "rate_limited" | "internal";

export type EscalationMechanism = "afterFailure" | "router" | "advisor";

/**
 * What a company's escalation spent this month, shown with its usage.
 */
export type EscalationSpending = { budgetMicros: number, spentMicros: number, monthStart: string, };

export type EvaluatedCaseView = { name: string, request: string, criteria: Array<string>,
/**
 * For the version evaluated; `None` while not played.
 */
result: CaseResultView | null,
/**
 * For the active version played beside it.
 */
reference: CaseResultView | null, regression: boolean, };

/**
 * Body of `POST /admin/skills/{id}/evaluations`: the version tried.
 */
export type EvaluationRequest = { version: number, };

/**
 * Body of `PUT /admin/evaluation-settings`: checked against the platform's
 * bounds by the service, which says them in its refusal.
 */
export type EvaluationSettingsUpdate = { maxCostMicros: number, };

/**
 * `GET /admin/evaluation-settings`.
 */
export type EvaluationSettingsView = {
/**
 * What the company's evaluations may cost over the window, in
 * micro-dollars.
 */
maxCostMicros: number,
/**
 * Whether it is the company's own limit, not the platform's.
 */
own: boolean,
/**
 * What they cost over the window, today included.
 */
spentMicros: number,
/**
 * The days the limit counts.
 */
windowDays: number,
/**
 * The platform's limit, which applies without the company's own.
 */
platformMaxCostMicros: number,
/**
 * What a company may set: from this much…
 */
minCostMicros: number,
/**
 * …to this much.
 */
maxCostCeilingMicros: number, };

export type EvaluationStatus = "queued" | "running" | "completed" | "failed";

export type ExportAbsence = { startsAt: string, endsAt: string,
/**
 * Who stood in, by name.
 */
delegate: string, };

/**
 * The person's account, units and roles.
 */
export type ExportAccount = { id: string, email: string, displayName: string, jobTitle: string | null, status: string, clearance: string,
/**
 * What access policies read of the person (ADR-023).
 */
attributes: Record<string, unknown>, locale: string, createdAt: string, lastLoginAt: string | null, units: Array<ExportUnit>,
/**
 * The units the person leads, by name.
 */
leads: Array<string>, roles: Array<ExportRole>, };

export type ExportApproval = { runId: string, tool: string, actionSummary: string, payload: unknown, status: string, createdAt: string, decidedAt: string | null, decisionComment: string | null, };

export type ExportAttachment = { fileName: string,
/**
 * `pdf`, `docx`, `markdown`, `text`, `png`, `jpeg`, `gif` or `webp`.
 */
kind: string, byteSize: number, };

export type ExportAuthorization = { connector: string, scopes: string, authorizedAt: string, };

export type ExportConversation = { id: string, title: string, visibility: string, createdAt: string, updatedAt: string, archivedAt: string | null,
/**
 * What the assistant reads in place of the first messages (ADR-145).
 */
summary: string | null,
/**
 * The messaging thread it is held in (ADR-127, ADR-135, ADR-140).
 */
messaging: ExportThread | null, messages: Array<ExportMessage>, };

export type ExportDecision = { tool: string, status: string, decidedAt: string | null, decisionComment: string | null, };

export type ExportDeliverable = { kind: string, title: string, content: unknown, status: string, createdAt: string, };

export type ExportIdentity = {
/**
 * `slack`, `telegram` or `teams`.
 */
kind: string, gateway: string,
/**
 * The person's identifier in the messaging service.
 */
externalId: string, displayName: string | null, address: string | null, createdAt: string, };

/**
 * The invitation still awaiting the person: who sent it, by name.
 */
export type ExportInvitation = { invitedBy: string | null, createdAt: string, expiresAt: string, };

export type ExportLink = { connector: string,
/**
 * Who the provider says the account is.
 */
subject: string, address: string, scopes: string, createdAt: string, };

/**
 * The person's account at the company's standard mail, without its
 * password (ADR-205).
 */
export type ExportMailAccount = { connector: string, username: string, linkedAt: string, };

export type ExportMemory = { kind: string, title: string, content: string, status: string, createdAt: string, expiresAt: string | null, };

export type ExportMessage = {
/**
 * `user` or `assistant`.
 */
role: string, content: string, createdAt: string,
/**
 * The files joined to it, named: their bytes stay downloadable from
 * the conversation (ADR-262).
 */
attachments: Array<ExportAttachment>, };

export type ExportMission = { title: string, description: string, status: string, createdAt: string, finishedAt: string | null, result: string | null, };

/**
 * What a request came to (ADR-245): kept twenty-five months, after its
 * conversation if that goes first.
 */
export type ExportOutcome = { runId: string,
/**
 * `completed`, `failed` or `cancelled`.
 */
outcome: string,
/**
 * The person's primary unit when it ended; none since removed.
 */
orgUnitId: string | null, actionsApproved: number, actionsRefused: number,
/**
 * The skill it loaded estimated to save the most; none since removed.
 */
skillId: string | null,
/**
 * The time that skill was estimated to save then, in minutes.
 */
skillMinutes: number | null,
/**
 * The person's answer, in minutes.
 */
timeSavedAnswer: number | null, answeredAt: string | null, finishedAt: string, };

/**
 * The account as the company's identity provider made it through SCIM.
 */
export type ExportProvisioning = { externalId: string | null, createdAt: string, removedAt: string | null, };

export type ExportRole = { name: string,
/**
 * `tenant`, `org_unit` or `self`.
 */
scope: string, unit: string | null, includeDescendants: boolean, expiresAt: string | null, };

export type ExportRun = { id: string, conversationId: string | null,
/**
 * The run that delegated to this one, for a sub-agent's (ADR-098).
 */
parentRunId: string | null, objective: string, status: string, channel: string, createdAt: string, finishedAt: string | null, toolCalls: Array<ExportToolCall>, };

/**
 * A group the company's identity provider put the person in through SCIM
 * (ADR-258).
 */
export type ExportScimGroup = { name: string, createdAt: string, };

/**
 * The person's second factor (ADR-200): whether it is on, since when, and
 * the recovery codes left. Never its secret nor a code.
 */
export type ExportSecondFactor = { enabled: boolean, enabledAt: string | null, recoveryCodesLeft: number, };

/**
 * A session: when, from which address, with what browser.
 */
export type ExportSession = { createdAt: string, lastSeenAt: string, expiresAt: string, revokedAt: string | null, ip: string | null, userAgent: string | null, };

/**
 * An identity provider the person signs in through.
 */
export type ExportSignIn = { provider: string, kind: string, subject: string, createdAt: string, lastUsedAt: string, };

export type ExportTask = { title: string, instruction: string,
/**
 * 1 = Monday.
 */
weekdays: Array<number>, timeOfDay: string, timeZone: string, createdAt: string, };

/**
 * Where a conversation is held in a messaging service: the person there,
 * the channel and the thread.
 */
export type ExportThread = {
/**
 * `slack`, `telegram` or `teams`.
 */
kind: string, gateway: string, externalId: string, channel: string, thread: string, createdAt: string, activeAt: string, closedAt: string | null, };

export type ExportToolCall = { tool: string,
/**
 * `allow`, `require_approval` or `deny`.
 */
decision: string, status: string, input: unknown, createdAt: string, };

export type ExportTrigger = { title: string, instruction: string, enabled: boolean, createdAt: string, };

export type ExportUnit = { name: string, primary: boolean, };

/**
 * What the assistant consumed for the person in a month, of one kind.
 */
export type ExportUsage = {
/**
 * The month's first instant.
 */
month: string,
/**
 * `llm` or `embedding`.
 */
kind: string, inputTokens: number, outputTokens: number,
/**
 * What it cost the company (ADR-212): the cost on its own key, the
 * amount re-invoiced on the operator's.
 */
costMicros: number, };

/**
 * An entry as exported: its place and seal in the company's chain, then
 * what it records. It names what changed, never a secret or a message's
 * content.
 */
export type ExportedAuditEntry = { place: number,
/**
 * In hexadecimal.
 */
seal: string, id: number, occurredAt: string, actorType: AuditActor, actorUserId: string | null, onBehalfOfUserId: string | null, runId: string | null, action: string, resourceType: string | null, resourceId: string | null, outcome: AuditOutcome, reason: string | null, metadata: Record<string, unknown>,
/**
 * The address the request came from, without the mask of a single
 * host.
 */
ip: string | null, requestId: string | null, };

/**
 * Who the person is on the gateway's service.
 */
export type GatewayIdentity = {
/**
 * Their Slack user, their Telegram identifier, or their Microsoft
 * Entra object (Teams).
 */
externalId: string,
/**
 * The address Slack or Teams gave as theirs when they linked it.
 */
address: string | null,
/**
 * The name Telegram showed when they linked it (ADR-133).
 */
name: string | null, linkedAt: string, };

/**
 * Body of `POST /account/gateways/link/preview` and `POST
 * /account/gateways/link`: the code of the link Slack or a Teams bot
 * gave, from its fragment.
 */
export type GatewayLinkCode = { code: string, };

/**
 * A Telegram link under way (ADR-133).
 */
export type GatewayLinkPending = { expiresAt: string,
/**
 * How Telegram showed whoever accepted the link, to confirm; `None`
 * until then. A name anyone chooses never starts with `@`, which only
 * a Telegram username does.
 */
claimedBy: string | null,
/**
 * Their Telegram identifier, which no one chooses.
 */
claimedId: string | null, };

/**
 * `POST /account/gateways/link/preview`: what the link would link.
 */
export type GatewayLinkPreview = { gatewayId: string,
/**
 * `slack` or `teams`.
 */
type: string, name: string, workspaceName: string,
/**
 * The Slack user, or the Teams user's Microsoft Entra object, the
 * link names.
 */
externalId: string, expiresAt: string, };

/**
 * Body of `PATCH /admin/gateways/{id}`: an absent field is left as it
 * stands.
 */
export type GatewayUpdate = { name?: string, enabled?: boolean,
/**
 * A new token of the same application, or of one of the same
 * workspace; of the same Telegram bot.
 */
botToken?: string, signingSecret?: string,
/**
 * A new client secret of the Teams bot's application.
 */
clientSecret?: string, };

/**
 * A gateway of the company.
 */
export type GatewayView = { id: string,
/**
 * `slack`, `telegram` or `teams`.
 */
type: string, name: string, enabled: boolean,
/**
 * The workspace Slack said the application is installed in; the
 * Telegram bot's identifier; the Teams bot's Microsoft Entra directory.
 */
workspaceId: string,
/**
 * Its name; the Telegram bot's username; the Teams bot's directory.
 */
workspaceName: string,
/**
 * The application's bot user; the Telegram bot's identifier; the Teams
 * bot's application (Microsoft App ID).
 */
botUserId: string,
/**
 * Where Slack sends the application's events (« Event Subscriptions »);
 * where Telegram sends the bot's updates, which the platform told it;
 * the Teams bot's messaging endpoint, to give the Azure bot.
 */
eventsUrl: string,
/**
 * Whether its bot's token and its signing secret (Slack) or its
 * webhook's secret (Telegram), or its client secret (Teams), are
 * stored.
 */
secretsStored: boolean,
/**
 * How many people linked their identity.
 */
identities: number,
/**
 * The permissions the application asks for that Slack said its token
 * lacks (ADR-132); `None` when Slack has not said its permissions.
 */
missingScopes: Array<string> | null,
/**
 * Those Slack said it has beyond what it asks for: a token stronger
 * than the platform needs.
 */
extraScopes: Array<string> | null,
/**
 * When Slack was last asked what the token is.
 */
scopesCheckedAt: string | null, createdAt: string, updatedAt: string, };

/**
 * `GET /admin/gateways`.
 */
export type Gateways = { gateways: Array<GatewayView>,
/**
 * The bot token scopes a Slack application is given.
 */
slackScopes: Array<string>,
/**
 * The bot events it subscribes to.
 */
slackEvents: Array<string>, };

/**
 * `GET /admin/getting-started`: the steps its reader takes, at least one.
 */
export type GettingStarted = { steps: Array<GettingStartedItem>, };

export type GettingStartedItem = { step: GettingStartedStepView,
/**
 * The company's state says it is done.
 */
done: boolean, };

/**
 * A step of the company's start, each taken by whoever holds its
 * permission on the whole company.
 */
export type GettingStartedStepView = "model" | "organization" | "accounts" | "secondAdministrator" | "skills" | "connectors";

/**
 * A company's Google Workspace client, as `ConnectorView` shows it.
 */
export type GoogleWorkspaceApp = { clientId: string,
/**
 * The address to register as the client's authorised redirect URI.
 */
redirectUri: string, secretStored: boolean,
/**
 * How many people linked their account.
 */
links: number,
/**
 * Its tools may send e-mail and create events.
 */
writeTools: boolean,
/**
 * Google revokes the people's grants when the platform lets go of
 * their links (ADR-194).
 */
revokesGrants: boolean, };

/**
 * Body of `POST /admin/scim/groups/{id}/roles`.
 */
export type GroupRoleGrant = { roleId: string, scope: AssignmentScope, };

/**
 * A role a group gives each of its members, on a scope.
 */
export type GroupRoleView = { id: string, roleId: string, roleName: string, scope: AssignmentScope,
/**
 * Role and scope, readable.
 */
label: string,
/**
 * How many hold the role through the group.
 */
holders: number, };

/**
 * `GET /health`: answered once the database answers.
 */
export type Health = {
/**
 * Always `ok`.
 */
status: string,
/**
 * A platform model provider is configured (companies may have their own).
 */
llm: boolean, };

/**
 * What the assistant keeps of a conversation's earlier messages (ADR-145,
 * ADR-146): their summary, which it rereads instead of them, the last
 * message it covers and how many its text reflects; how many of the
 * messages up to it its text does not reflect, erased by the retention
 * with older ones (ADR-256); and how many of the messages after it, should
 * it lag, are neither summarised nor reread yet (ADR-149).
 */
export type HistorySummary = {
/**
 * None once erased by the retention (ADR-256).
 */
summary: string | null, throughMessageId: string,
/**
 * The messages its text reflects, up to the last it covers: none
 * without a text.
 */
foldedMessages: number,
/**
 * The messages up to the last it covers, before those, that it no
 * longer reflects: all of them once its text is erased.
 */
notReflected: number, notReplayed: number, };

/**
 * Body of `PUT /admin/hourly-cost`: whole euros, or none to remove it.
 */
export type HourlyCostUpdate = { euros: number | null, };

/**
 * `GET /admin/hourly-cost`: the company's average loaded hourly cost, in
 * whole euros, if one is set, and its bounds.
 */
export type HourlyCostView = { euros: number | null, min: number, max: number, };

export type HttpMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE";

/**
 * Body of `PATCH /admin/identity-providers/{id}`: absent fields are
 * unchanged. Kind, issuer and client are not: another provider is declared.
 */
export type IdentityProviderUpdate = { name?: string,
/**
 * A new secret replaces the stored one.
 */
clientSecret?: string,
/**
 * SAML: the provider's metadata anew (its certificates rolled over).
 */
metadata?: string, domains?: Array<string>, enabled?: boolean, required?: boolean, createAccounts?: boolean, };

export type IdentityProviderView = { id: string,
/**
 * `microsoft`, `google`, `oidc` or `saml`.
 */
kind: string, name: string, issuer: string, clientId: string,
/**
 * E-mail domains whose accounts sign in through it.
 */
domains: Array<string>, enabled: boolean,
/**
 * Its domains' accounts sign in through it alone, but for the
 * company's administrators of its sign-in (ADR-066).
 */
required: boolean,
/**
 * It creates the account of a person of its domains at their first
 * sign-in through the company's link (ADR-067).
 */
createAccounts: boolean,
/**
 * The company's sign-in link that names it, to hand out (ADR-067).
 */
signInLink: string, secretStored: boolean, createdAt: string, updatedAt: string, };

/**
 * `GET /admin/identity-providers`.
 */
export type IdentityProvidersView = {
/**
 * The server can seal client secrets (`MIMORYA_MASTER_KEY`).
 */
secretsAvailable: boolean,
/**
 * The address to register at the provider for the return of a sign-in.
 */
redirectUri: string,
/**
 * SAML: the company's own entity ID (identifier) and the address
 * responses are posted to, to register at the provider.
 */
samlEntityId: string, samlAcsUrl: string, providers: Array<IdentityProviderView>,
/**
 * Every domain the providers cover, and its proof (ADR-069).
 */
domains: Array<DomainProofView>, };

export type InboundHook = { id: string, title: string,
/**
 * Sent as the author's, followed by what was posted.
 */
instruction: string,
/**
 * Paused when `false`: a delivery answers as to an unknown hook.
 */
enabled: boolean,
/**
 * Where a system posts, under the API (`/api` from outside).
 */
path: string,
/**
 * The same, in full, from the application's public origin.
 */
url: string, lastDelivery: LastDelivery | null,
/**
 * Where the last run a delivery started is, while that conversation
 * exists.
 */
lastConversationId: string | null, };

/**
 * `GET /inbound-hooks`: the reader's own, oldest first.
 */
export type InboundHookList = { hooks: Array<InboundHook>,
/**
 * How many one may keep.
 */
maxHooks: number,
/**
 * Deliveries a hook takes in an hour.
 */
maxPerHour: number,
/**
 * What a delivery may post, at most.
 */
maxBodyBytes: number, };

/**
 * `POST /inbound-hooks` and `POST /inbound-hooks/{id}/token`: the token,
 * shown this once.
 */
export type InboundHookToken = { id: string, path: string, url: string,
/**
 * Sent by the system as `Authorization: Bearer <token>`.
 */
token: string, };

/**
 * Body of `PATCH /inbound-hooks/{id}`: what changes; the rest stays.
 */
export type InboundHookUpdate = { title?: string, instruction?: string, enabled?: boolean, };

/**
 * Body of `PUT /account/interface`: what changes, one choice at least;
 * one absent stays as chosen.
 */
export type InterfaceChange = { advancedAdministration?: boolean, gettingStartedHidden?: boolean, };

/**
 * What the personal export holds of how the person's interface opens.
 */
export type InterfaceSettings = {
/**
 * The administration opens in its advanced view, every tab shown;
 * otherwise in its simple one.
 */
advancedAdministration: boolean,
/**
 * The administration's « Mise en route » is hidden (ADR-237).
 */
gettingStartedHidden: boolean, };

/**
 * `POST /auth/invitation`: who the invitation is for.
 */
export type InvitationDetails = { email: string, displayName: string, company: string, expiresAt: string, };

/**
 * `POST /admin/users/{id}/invitation`: a new link; the former one stops working.
 */
export type InvitationIssued = { invitation: IssuedInvitation, };

/**
 * An invitation link just issued: e-mailed, or to transmit.
 */
export type IssuedInvitation = { expiresAt: string, emailed: boolean,
/**
 * Shown once, when no e-mail went out.
 */
link: string | null,
/**
 * Why no e-mail went out.
 */
problem: string | null, };

/**
 * A version of Jev's price in USD per million tokens, as read on a date
 * at a source.
 */
export type JevPrice = { model: string, inputPerMtok: number, outputPerMtok: number, readOn: string, source: string, };

/**
 * A unit's knowledge shared with another.
 */
export type KnowledgeShareView = { id: string,
/**
 * The unit whose space is shared.
 */
sourceOrgUnitId: string,
/**
 * The unit whose members read it.
 */
targetOrgUnitId: string,
/**
 * Whether the members of the units under the target read it too.
 */
includeDescendants: boolean,
/**
 * The memory filed in the shared unit's space.
 */
memory: boolean,
/**
 * The documents deposited there.
 */
documents: boolean,
/**
 * The highest sensitivity read through it.
 */
maxSensitivity: Sensitivity,
/**
 * ISO 8601; absent, until removed.
 */
expiresAt: string | null, createdAt: string, };

/**
 * `GET /admin/knowledge-shares`.
 */
export type KnowledgeShares = { shares: Array<KnowledgeShareView>,
/**
 * The company's units, each with its parent.
 */
units: Array<ShareableUnit>, };

/**
 * What became of the last delivery.
 */
export type LastDelivery = { at: string, outcome: DeliveryOutcome,
/**
 * Why it did not run, as the platform says it.
 */
problem: string | null, };

/**
 * What became of the last occurrence.
 */
export type LastOccurrence = { at: string, outcome: OccurrenceOutcome,
/**
 * Why it did not run, as the platform says it.
 */
problem: string | null, };

/**
 * Body of `POST /auth/invitation/accept` and `POST /auth/password-reset/complete`:
 * the password chosen with a link.
 */
export type LinkPassword = { token: string, password: string, };

/**
 * Body of `POST /auth/invitation` and `POST /auth/password-reset/link`: the
 * link to open.
 */
export type LinkToken = { token: string, };

/**
 * The account linked: never its token.
 */
export type LinkedAccount = {
/**
 * As the provider's token said it.
 */
address: string,
/**
 * The permissions the person granted, as the provider listed them.
 */
scopes: Array<string>,
/**
 * Those the application asks now that the person did not grant: the
 * tools that need them say so until the person links again (ADR-119);
 * none while the connector is unavailable.
 */
toGrant: Array<string>,
/**
 * What the tools may do with it now: the provider's permissions they
 * need that it grants, writing only when the application lets it; none
 * while the link does not serve (ADR-120).
 */
can: Array<string>, linkedAt: string, };

export type LinkedMailAccount = { username: string, linkedAt: string, };

/**
 * Body of `PUT /admin/llm` and `PUT /admin/llm/verification`: a provider of
 * the company's own.
 */
export type LlmChoice = { provider: string,
/**
 * Absent or blank: the provider's default model.
 */
model?: string, baseUrl?: string,
/**
 * Absent: the stored key is kept (same endpoint only).
 */
apiKey?: string, };

/**
 * A provider of the company's own, for its runs or for reviews.
 */
export type LlmSettingsView = { provider: string, model: string, baseUrl: string | null, keyStored: boolean,
/**
 * Present in the price table: costs are estimated.
 */
priced: boolean,
/**
 * The stored configuration can serve (key readable, endpoint still listed…).
 */
usable: boolean,
/**
 * Why it cannot, when it cannot (French).
 */
problem: string | null, updatedAt: string, };

/**
 * `POST /admin/llm/test` and `POST /admin/llm/verification/test`.
 */
export type LlmTestResult = { ok: boolean, provider: string, model: string,
/**
 * The provider's refusal, as shown to users (never the key).
 */
error: string | null, };

/**
 * `GET /admin/llm`.
 */
export type LlmView = {
/**
 * The server can seal keys (`MIMORYA_MASTER_KEY`).
 */
secretsAvailable: boolean, platform: PlatformModel | null, settings: LlmSettingsView | null,
/**
 * The provider the company chose apart to review its answers (ADR-108);
 * without it, or while it cannot be used, its runs' model reviews them.
 */
verification: LlmSettingsView | null, providers: Array<ProviderKind>,
/**
 * Endpoints the operator lists for self-hosted providers.
 */
endpoints: Array<string>, };

/**
 * Body of `PUT /account/mail`: the identifier and password the person
 * signs in with at their company's mail servers. The password is taken
 * as typed, spaces included, and never printed.
 */
export type MailAccountLink = { username: string, password: string, };

export type MailAccountView = { connectorId: string, name: string,
/**
 * An account may be linked: the mail is enabled and the person may
 * use connectors.
 */
available: boolean,
/**
 * The hosts the person's password goes to: its IMAP and SMTP servers'
 * and its agenda's.
 */
hosts: Array<string>, linked: LinkedMailAccount | null, };

/**
 * The IMAP server, over implicit TLS (993 usually).
 */
export type MailImapServer = { host: string, port: number, };

/**
 * A company's standard mail, as `ConnectorView` shows it.
 */
export type MailServerView = { imap: MailImapServer, smtp: MailSmtpServer, caldav: string | null,
/**
 * Its tools may send e-mail and create events.
 */
writeTools: boolean,
/**
 * How many people linked their account there.
 */
accounts: number, };

/**
 * How the SMTP server is secured: TLS from the first byte (465 usually),
 * or STARTTLS, which it must offer (587 usually).
 */
export type MailSmtpSecurity = "tls" | "starttls";

/**
 * The SMTP server a person's e-mails leave through.
 */
export type MailSmtpServer = { host: string, port: number, security: MailSmtpSecurity, };

/**
 * Body of `POST /memory`.
 */
export type ManualMemory = { space: MemorySpace, kind: ManualMemoryKind, title: string, content: string, };

/**
 * What a user may write by hand (episodes come from runs).
 */
export type ManualMemoryKind = "preference" | "fact" | "procedure" | "decision" | "lesson";

/**
 * An MCP server reached over HTTPS (editable from the administration).
 */
export type McpEndpoint = {
/**
 * Its tools are named `mcp_<prefix>_<tool>`.
 */
prefix: string, url: string, tokenStored: boolean,
/**
 * OAuth declared on it (ADR-171), which no typed token goes with.
 */
oauth: McpOAuth | null,
/**
 * The version of its OAuth, declared or not, that a declaration names
 * to replace only what its administrator saw (ADR-176).
 */
oauthVersion: string, };

/**
 * OAuth declared on an MCP server, as `McpEndpoint` shows it and its
 * declaration answers it.
 */
export type McpOAuth = { issuer: string,
/**
 * The resource tokens are asked for.
 */
resource: string, authorizationEndpoint: string, tokenEndpoint: string, clientId: string, clientAuth: OAuthClientAuth, scopes: Array<string>, clientSecretStored: boolean,
/**
 * Whether the platform registered this client itself (ADR-173).
 */
registered: boolean,
/**
 * When the secret of the client the platform registered expires, if
 * it does.
 */
clientSecretExpiresAt: string | null,
/**
 * Whether its authorization server names a revocation endpoint, where
 * the tokens the platform lets go of are revoked (ADR-172).
 */
revocable: boolean,
/**
 * The authorization given under this declaration, if any.
 */
authorization: McpOAuthAuthorization | null,
/**
 * Whether each person authorizes the server for themself (ADR-174),
 * rather than the company.
 */
perPerson: boolean,
/**
 * How many people authorized it for themselves: never who.
 */
personAuthorizations: number,
/**
 * Whether its authorization server must prove that each person
 * authorizes with their own account (ADR-175).
 */
verifiesIdentity: boolean, };

/**
 * An MCP server's authorization, as its declaration shows it: never its
 * tokens.
 */
export type McpOAuthAuthorization = { authorizedAt: string,
/**
 * When the access token expires, if it does.
 */
expiresAt: string | null,
/**
 * Whether a refresh token is kept.
 */
renewable: boolean, scopes: Array<string>,
/**
 * When its access token was last renewed, if it was since it was given.
 */
renewedAt: string | null,
/**
 * Why its last renewal failed, the authorization kept (never a token):
 * tried again, cleared once renewed.
 */
renewalFailure: string | null, };

/**
 * Body of `PUT /admin/connectors/{id}/oauth`: declared again, everything
 * is replaced, the secret included.
 */
export type McpOAuthDeclaration = {
/**
 * The authorization server's issuer: needed when the server names
 * several, or none.
 */
issuer?: string,
/**
 * The client registered at the authorization server; absent when the
 * platform registers its own (`register`).
 */
clientId?: string,
/**
 * Absent or blank: a public client.
 */
clientSecret?: string,
/**
 * The platform registers its client at the authorization server
 * itself (RFC 7591, ADR-173): no identifier nor secret is then given.
 */
register?: boolean,
/**
 * Absent: those the server suggests.
 */
scopes?: Array<string>,
/**
 * Each person authorizes the server for themself (ADR-174); false, the
 * company does; absent, as under the declaration replaced (the company
 * for a first one, or after one that could not be read).
 */
perPerson?: boolean,
/**
 * Its authorization server proves, by an identity token, that each
 * person authorizes with their own account (ADR-175): only when each
 * person authorizes; absent, as under the declaration replaced.
 */
verifyIdentity?: boolean,
/**
 * The `oauthVersion` of the server as the form was opened: refused
 * if what is declared changed since (ADR-176); absent, not checked.
 */
replaces?: string, };

/**
 * Body of `PUT /admin/connectors/{id}/oauth/holder`: who authorizes the
 * server, changed without declaring it again (ADR-174).
 */
export type McpOAuthHolder = { perPerson: boolean, };

/**
 * `GET /auth/me`.
 */
export type Me = { user: MeUser, tenant: MeTenant,
/**
 * Roles held, readable: "Responsable d’équipe — Service technique et sous-unités".
 */
grants: Array<string>,
/**
 * Permissions of the catalog held somewhere.
 */
permissions: Array<string>, assistant: AssistantStatus,
/**
 * The administration opens in its advanced view (ADR-231).
 */
advancedAdministration: boolean,
/**
 * The administration's « Mise en route » is hidden (ADR-237).
 */
gettingStartedHidden: boolean, };

export type MeTenant = { id: string, name: string,
/**
 * The demonstration company (fictitious data).
 */
demo: boolean, };

export type MeUser = { id: string, email: string, displayName: string, jobTitle: string | null, orgUnit: OrgUnitRef | null,
/**
 * Temporary password: nothing else is reachable until it is replaced.
 */
mustChangePassword: boolean,
/**
 * False when the account signs in through its company's identity
 * provider only (ADR-064): it has no password to change.
 */
hasPassword: boolean, };

export type MechanismView = { key: EscalationMechanism, label: string, available: boolean,
/**
 * Why it may not be turned on (in French).
 */
reason: string | null, };

export type MemoryItem = { id: string, scope: MemoryScope,
/**
 * Name of the unit sharing it, for a unit's memory.
 */
orgUnit: string | null, kind: MemoryKind, title: string, content: string, status: MemoryStatus, source: MemorySource,
/**
 * How many times the assistant recalled it.
 */
useCount: number, lastUsedAt: string | null, updatedAt: string,
/**
 * The user may delete it (and validate it, when proposed).
 */
canManage: boolean, };

export type MemoryKind = "preference" | "fact" | "procedure" | "decision" | "lesson" | "episode";

/**
 * `GET /memory`.
 */
export type MemoryList = { items: Array<MemoryItem>,
/**
 * When older ones were left out, how many are listed at most: the
 * most recent ones (ADR-238).
 */
cutAt: number | null, };

/**
 * Body of `POST /memory/{id}/review`: the decision on a proposed memory.
 */
export type MemoryReview = { decision: ReviewDecision, };

/**
 * The space a memory belongs to.
 */
export type MemoryScope = "user" | "org_unit" | "tenant" | "experience";

/**
 * Body of `PUT /admin/memory-settings`.
 */
export type MemorySettingsUpdate = { captureLessons: boolean, };

/**
 * `GET /admin/memory-settings`.
 */
export type MemorySettingsView = {
/**
 * A lesson is drawn from each run that used tools and proposed in the
 * personal memory of whom it served.
 */
captureLessons: boolean, };

/**
 * Where a memory comes from: written by hand, or by a run of the assistant.
 */
export type MemorySource = { type: string, id?: string, label?: string, };

/**
 * Where a user adds a memory: their own, their team's, the company's.
 */
export type MemorySpace = "personal" | "team" | "company";

export type MemoryStatus = "active" | "proposed" | "archived";

export type Message = { id: string, role: MessageRole, content: string, runId: string | null, metadata: MessageMetadata, createdAt: string,
/**
 * The files its author joined to it, in their order (ADR-262).
 */
attachments: Array<MessageAttachment>, };

/**
 * `POST /conversations/{id}/messages`: the run started for the message.
 */
export type MessageAccepted = { runId: string, messageId: string, };

/**
 * A file joined to a message.
 */
export type MessageAttachment = { id: string, fileName: string,
/**
 * `pdf`, `docx`, `markdown`, `text`, `png`, `jpeg`, `gif` or `webp`.
 */
kind: string, byteSize: number,
/**
 * A PDF's pages.
 */
pageCount: number | null,
/**
 * An image's width and height, in pixels.
 */
imageWidth: number | null, imageHeight: number | null, };

/**
 * What the platform records with a message (`messages.metadata`): written
 * with this type (`services::runs`), read back with it, a key off the
 * contract being an error.
 */
export type MessageMetadata = {
/**
 * How the run that wrote the message ended.
 */
status?: RunStatus,
/**
 * The first sources collected by the run.
 */
evidence?: Array<Citation>, verification?: Verification,
/**
 * What the message is to its mission, in a mission's conversation
 * (ADR-089).
 */
mission?: MissionPart,
/**
 * The inbound hook whose delivery sent the message, as its author's
 * (ADR-109): its instruction, then what was posted, enclosed.
 */
inboundHookId?: string,
/**
 * The service its author wrote it from: their company's Slack
 * application (`slack`, ADR-127) or Telegram bot (`telegram`, ADR-135).
 */
gateway?: string, };

export type MessageRole = "user" | "assistant";

/**
 * A company's Microsoft 365 application, as `ConnectorView` shows it.
 */
export type Microsoft365App = { directory: string, clientId: string,
/**
 * The address to register as the application's redirect URI (web).
 */
redirectUri: string, secretStored: boolean,
/**
 * How many people linked their account.
 */
links: number,
/**
 * Its tools may send e-mail and create events (ADR-119).
 */
writeTools: boolean,
/**
 * Whether Microsoft revokes the people's grants when the platform lets
 * go of their links: it does not (ADR-194).
 */
revokesGrants: boolean, };

export type Mission = { id: string, title: string, objective: string, successCriteria: Array<string>, status: MissionStatus,
/**
 * Where its stages run, and its answer is given.
 */
conversationId: string,
/**
 * Stages started, and how many it may start.
 */
stages: number, maxStages: number,
/**
 * What its stages cost so far, and how much they may.
 */
costMicros: number, maxCostMicros: number,
/**
 * Its final answer, once done.
 */
result: string | null,
/**
 * How its final answer was reviewed against its criteria.
 */
verification: Verification | null,
/**
 * Why it stopped unfinished.
 */
error: string | null, createdAt: string, finishedAt: string | null, };

/**
 * `GET /missions`: the reader's own, newest first.
 */
export type MissionList = { missions: Array<Mission>,
/**
 * How many may be under way at once, per person.
 */
maxUnderWay: number, };

/**
 * What a message is to its mission (ADR-089).
 */
export type MissionPart = "brief" | "resumption" | "progress";

/**
 * Body of `PUT /admin/mission-settings`: checked against the platform's
 * bounds by the service, which says them in its refusal.
 */
export type MissionSettingsUpdate = { maxStages: number, maxCostMicros: number, };

/**
 * `GET /admin/mission-settings`.
 */
export type MissionSettingsView = {
/**
 * How many stages the missions entrusted from now on may take.
 */
maxStages: number,
/**
 * What they may cost, in micro-dollars.
 */
maxCostMicros: number,
/**
 * Whether these are the company's own limits, not the platform's.
 */
own: boolean,
/**
 * The platform's limits, which apply without the company's own.
 */
platformMaxStages: number, platformMaxCostMicros: number,
/**
 * What a company may set: stages up to this many…
 */
maxStagesCeiling: number,
/**
 * …and a cost from this much…
 */
minCostMicros: number,
/**
 * …to this much.
 */
maxCostCeilingMicros: number, };

export type MissionStatus = "in_progress" | "awaiting_approval" | "done" | "failed" | "cancelled";

export type ModelEscalationSettings = { model: string, afterFailure: boolean, router: boolean, advisor: boolean, routes: RouterRoutes, monthlyBudgetMicros: number, maxPerRun: number, updatedAt: string, };

/**
 * Body of `PUT /admin/model-escalation`: checked by the service, which
 * says its bounds in its refusal.
 */
export type ModelEscalationUpdate = { model: string, afterFailure: boolean, router: boolean, advisor: boolean,
/**
 * Read only while the router is on.
 */
routes: RouterRoutes, monthlyBudgetMicros: number, maxPerRun: number, };

/**
 * `GET /admin/model-escalation`.
 */
export type ModelEscalationView = {
/**
 * The model of the company's runs, if it has one: its own provider's,
 * or the platform's in the formulas the operator gives it (ADR-209);
 * without one, nothing may be chosen.
 */
mainModel: string | null,
/**
 * Whether the escalation's calls go to the operator's key: they count
 * in the company's cap or credit as well as in its budget.
 */
onOperatorKey: boolean,
/**
 * The escalation chosen, if any.
 */
settings: ModelEscalationSettings | null,
/**
 * Why the escalation chosen does not serve now (in French): runs keep
 * the main model.
 */
problem: string | null,
/**
 * Each mechanism, and whether it may be turned on.
 */
mechanisms: Array<MechanismView>,
/**
 * What the mechanisms cost the company since the start of the month,
 * in micro-dollars: their real cost on its own key, the amount
 * re-invoiced on the operator's (ADR-209).
 */
spentMicros: number,
/**
 * The start of the month, in the platform's time zone (RFC 3339).
 */
monthStart: string,
/**
 * A monthly budget goes from this much…
 */
minBudgetMicros: number,
/**
 * …to this much.
 */
maxBudgetMicros: number,
/**
 * The most escalations a run may be allowed.
 */
maxPerRunCeiling: number, };

/**
 * Body of `PUT /admin/llm/preset`.
 */
export type ModelPresetChoice = {
/**
 * `economy`, `balanced` or `quality`.
 */
preset: string,
/**
 * The company's own Anthropic key, when none is kept or to replace it;
 * never returned, and refused for a preset on the operator's model.
 */
apiKey: string | null,
/**
 * The preset's `confirmation`, as the administrator accepted it: it
 * must be the question asked now, or nothing is applied.
 */
confirmed: string | null, };

/**
 * One preset, as the screen shows it.
 */
export type ModelPresetView = { key: string, label: string,
/**
 * What it does, in one sentence.
 */
summary: string,
/**
 * The model of the company's runs, and its name.
 */
model: string, modelName: string,
/**
 * The model an answer the review refuses goes to, if any, and its name.
 */
escalationModel: string | null, escalationModelName: string | null,
/**
 * The escalation's monthly budget, in micro-dollars.
 */
escalationBudgetMicros: number | null, escalationPerRun: number | null,
/**
 * From 1 (€) to 3 (€€€), beside the others.
 */
cost: number,
/**
 * Whether it applies on the model the operator supplies, its key
 * unused; otherwise it needs the company's own Anthropic key.
 */
onSupply: boolean,
/**
 * What applying it would replace or remove of what is stored, as the
 * administrator is asked it (in French); `None` when nothing is lost.
 * Applied without `confirmed`, it is refused.
 */
confirmation: string | null, };

/**
 * `GET /admin/llm/presets`.
 */
export type ModelPresetsView = {
/**
 * The preset the company's settings match exactly: `economy`,
 * `balanced` or `quality`; `custom` for any other setting; `unset`
 * while its runs have no model.
 */
current: string,
/**
 * The preset a company without a model starts with.
 */
suggested: string, presets: Array<ModelPresetView>,
/**
 * Whether an Anthropic key of the company's own is kept for its
 * conversations: a preset applied with its own key needs none typed.
 */
keyStored: boolean,
/**
 * Whether the secret store can keep a key (the operator's master key).
 */
secretsAvailable: boolean,
/**
 * Whether the operator supplies the company with its model (ADR-208).
 */
supplied: boolean,
/**
 * Whether its runs go to the operator's key now: a preset on its own
 * key would take them off it.
 */
onOperatorKey: boolean, };

/**
 * `GET /admin/model-supply`.
 */
export type ModelSupplyView = { formula: SupplyFormulaView,
/**
 * Where the company's runs go now, whatever its formula.
 */
runs: SupplyRunsView,
/**
 * The monthly cap, in micro-dollars, under the capped formula.
 */
monthlyCapMicros: number | null,
/**
 * Without a cap, at the operator's explicit asking.
 */
unlimited: boolean,
/**
 * The start of the month, in the platform's time zone (RFC 3339).
 */
monthStart: string,
/**
 * What the calls under the cap were re-invoiced this month.
 */
monthBilledMicros: number,
/**
 * The prepaid credit's balance: payments less what was consumed of it,
 * once the company has a credit.
 */
balanceMicros: number | null,
/**
 * The credit's payments, the latest first.
 */
payments: Array<CreditPayment>,
/**
 * The shares of the cap its administrators are told of by e-mail,
 * in percent, set by the operator (ADR-211).
 */
capAlertPercents: Array<number>,
/**
 * The shares of the last payment its balance falling to tells them.
 */
creditAlertPercents: Array<number>,
/**
 * Why its runs go no further on the operator's key now, if they go
 * there (in French).
 */
stopped: string | null, };

/**
 * Body of `POST /admin/users`: the account is invited (ADR-027).
 */
export type NewAccount = { email: string, displayName: string, jobTitle?: string, orgUnitId?: string,
/**
 * Absent: `internal`.
 */
clearance?: Sensitivity, };

/**
 * Body of the making of a token (`POST /admin/audit/export-tokens`,
 * `POST /admin/scim/tokens`).
 */
export type NewBearerToken = {
/**
 * What the token is for: the system that holds it.
 */
name: string, };

/**
 * Body of `POST /admin/connectors`: an MCP server over HTTPS. The prefix,
 * address and token are checked by the platform (ADR-025).
 */
export type NewConnector = { name: string, prefix: string, url: string,
/**
 * Absent or blank: none.
 */
token?: string,
/**
 * Absent: enabled.
 */
enabled?: boolean, };

/**
 * Body of `POST /conversations`.
 */
export type NewConversation = { title?: string, };

/**
 * Body of `POST /admin/connectors/google-workspace`: the OAuth client
 * declared in the company's Google Cloud project, with delegated
 * permissions.
 */
export type NewGoogleWorkspaceConnector = { name: string,
/**
 * The OAuth client ID, ending with `.apps.googleusercontent.com`.
 */
clientId: string, clientSecret: string,
/**
 * Absent: enabled.
 */
enabled?: boolean,
/**
 * Whether its tools may send e-mail and create events in the person's
 * name, each validated. Absent: they only read.
 */
writeTools?: boolean, };

/**
 * Body of `POST /admin/identity-providers`. What designates the provider
 * depends on its kind: the directory (tenant ID) of a Microsoft Entra ID,
 * nothing for Google, the issuer's address for OpenID Connect, each with
 * the company's client and its secret; a SAML provider's metadata alone.
 */
export type NewIdentityProvider = { kind: string,
/**
 * Absent or blank: the kind's name ("Microsoft 365", "Google Workspace").
 */
name?: string, directoryId?: string, issuer?: string,
/**
 * Absent for SAML.
 */
clientId?: string, clientSecret?: string,
/**
 * SAML: the provider's metadata (XML).
 */
metadata?: string, domains: Array<string>,
/**
 * Absent: enabled.
 */
enabled?: boolean,
/**
 * Absent: not required (ADR-066).
 */
required?: boolean,
/**
 * Absent: no account created (ADR-067).
 */
createAccounts?: boolean, };

/**
 * Body of `POST /inbound-hooks`.
 */
export type NewInboundHook = { title: string, instruction: string,
/**
 * Paused from the start when `false`; receives by default.
 */
enabled?: boolean, };

/**
 * Body of `POST /admin/knowledge-shares`.
 */
export type NewKnowledgeShare = { sourceOrgUnitId: string, targetOrgUnitId: string, includeDescendants?: boolean, memory: boolean, documents: boolean, maxSensitivity: Sensitivity,
/**
 * ISO 8601; absent, until removed.
 */
expiresAt?: string, };

/**
 * Body of `POST /admin/connectors/mail-server`.
 */
export type NewMailServerConnector = { name: string, imap: MailImapServer, smtp: MailSmtpServer,
/**
 * The address of its CalDAV agenda (`https://…`). Absent or blank:
 * none.
 */
caldav?: string,
/**
 * Absent: enabled.
 */
enabled?: boolean,
/**
 * Whether its tools may send e-mail and create events in the person's
 * name, each validated. Absent: they only read.
 */
writeTools?: boolean, };

/**
 * Body of `POST /conversations/{id}/messages`: words, files joined
 * beforehand (ADR-262), or both.
 */
export type NewMessage = {
/**
 * Empty only with files.
 */
content: string,
/**
 * The files joined and not sent yet, in the order the message gives
 * them.
 */
attachmentIds?: Array<string>, };

/**
 * Body of `POST /admin/connectors/microsoft365`: the application declared
 * in the company's Microsoft Entra directory, with delegated permissions.
 */
export type NewMicrosoft365Connector = { name: string,
/**
 * The directory (tenant) ID, a GUID.
 */
directory: string,
/**
 * The application (client) ID, a GUID.
 */
clientId: string, clientSecret: string,
/**
 * Absent: enabled.
 */
enabled?: boolean,
/**
 * Whether its tools may send e-mail and create events in the person's
 * name, each validated (ADR-119). Absent: they only read.
 */
writeTools?: boolean, };

/**
 * Body of `POST /missions`.
 */
export type NewMission = { title: string, objective: string, successCriteria: Array<string>, };

/**
 * Body of `POST /admin/org-units`. The type is checked by the route, which
 * names an unknown one in French.
 */
export type NewOrgUnit = { parentId: string, name: string, type: OrgUnitType, };

/**
 * Body of `POST /admin/policies`: a deny policy.
 */
export type NewPolicy = { description: string, permissions: Array<string>,
/**
 * `{ all }`, `{ any }`, `{ not }` or a comparison, as `PolicyView.condition`.
 */
condition: Record<string, unknown>,
/**
 * Absent: enabled.
 */
enabled?: boolean, };

/**
 * Body of `POST /admin/policy-proposals`: the allow policy as it will
 * stand, a new one or `policyId` changed.
 */
export type NewPolicyProposal = { policyId?: string,
/**
 * The version of `policyId` the proposal starts from (its `updatedAt`,
 * to the millisecond): changed since, the proposal is refused rather
 * than made on a policy its author did not see. Absent: as it stands.
 */
policyUpdatedAt?: string, description: string, permissions: Array<string>,
/**
 * `{ all }`, `{ any }`, `{ not }` or a comparison, as `PolicyView.condition`.
 */
condition: Record<string, unknown>,
/**
 * Absent: enabled.
 */
enabled?: boolean, };

/**
 * Body of `POST /admin/connectors/rest`: a REST API and its operations,
 * checked as a whole by the platform (ADR-112).
 */
export type NewRestConnector = { name: string, prefix: string, url: string,
/**
 * Absent or blank: `Authorization: Bearer`.
 */
tokenHeader?: string,
/**
 * Absent or blank: none.
 */
token?: string,
/**
 * Absent: enabled.
 */
enabled?: boolean, operations: Array<RestOperation>, };

/**
 * Body of `POST /admin/roles`: a custom role and its permissions.
 */
export type NewRole = { name: string,
/**
 * Absent: none.
 */
description?: string, permissions: Array<string>, };

/**
 * Body of `POST /scheduled-tasks`.
 */
export type NewScheduledTask = { title: string, instruction: string, weekdays: Array<number>, time: string, timeZone: string,
/**
 * Paused from the start when `false`; runs by default.
 */
enabled?: boolean, };

/**
 * Body of `POST /admin/skills`: a skill and its first version, a draft.
 */
export type NewSkill = { name: string, description: string, content: string, changelog?: string,
/**
 * What an answer that follows the version must meet, one per line
 * (ADR-106): blank ones are left out, and 8 at most may remain, of 300
 * characters at most (`skill_quality::criteria_problem`).
 */
qualityCriteria?: Array<string>,
/**
 * Whether the version asks for the company's escalation model
 * (ADR-207); absent: it does not.
 */
modelEscalation?: boolean, };

/**
 * Body of `POST /admin/skills/{id}/versions`: a new draft version.
 */
export type NewSkillVersion = { content: string, changelog?: string,
/**
 * What an answer that follows the version must meet, one per line
 * (ADR-106): blank ones are left out, and 8 at most may remain, of 300
 * characters at most (`skill_quality::criteria_problem`); `[]` for
 * none. Absent: those of the version active.
 */
qualityCriteria?: Array<string>,
/**
 * Whether the version asks for the company's escalation model
 * (ADR-207). Absent: as the version active does.
 */
modelEscalation?: boolean, };

/**
 * Body of `POST /admin/gateways/slack`: the company's Slack application,
 * installed in its workspace.
 */
export type NewSlackGateway = { name: string,
/**
 * Its « Bot User OAuth Token » (`xoxb-…`).
 */
botToken: string,
/**
 * Its « Signing Secret ».
 */
signingSecret: string,
/**
 * Absent: enabled.
 */
enabled?: boolean, };

/**
 * Body of `POST /admin/gateways/teams`: the company's Microsoft Teams bot
 * (ADR-138).
 */
export type NewTeamsGateway = { name: string,
/**
 * The Azure bot's application (Microsoft App ID).
 */
appId: string,
/**
 * The Microsoft Entra directory (tenant) of the bot and the company.
 */
directoryId: string,
/**
 * The application's client secret.
 */
clientSecret: string,
/**
 * Absent: enabled.
 */
enabled?: boolean, };

/**
 * Body of `POST /admin/gateways/telegram`: the company's Telegram bot
 * (ADR-133).
 */
export type NewTelegramGateway = { name: string,
/**
 * The token BotFather gave the bot (`123456789:…`).
 */
botToken: string,
/**
 * Absent: enabled.
 */
enabled?: boolean, };

/**
 * `GET /account/notifications`: what the person chose, and whether the
 * monthly report is theirs to ask for (`value:read` on the whole
 * company), its choice shown only then.
 */
export type NotificationChoices = { approvals: boolean, ownRuns: boolean, missionEnds: boolean, monthlyReport: boolean, monthlyReportOffered: boolean, };

/**
 * The body of `PUT /account/notifications`, and what a person's export
 * tells of it: each kind of e-mail, received or not. Invitations and
 * password resets are always sent.
 */
export type NotificationSettings = {
/**
 * The requests awaiting their validation, as a manager or standing in
 * for one, and the reminders before they expire.
 */
approvals: boolean,
/**
 * Their scheduled tasks' runs, missions' stages and hooks' runs
 * awaiting it.
 */
ownRuns: boolean,
/**
 * The end of their missions.
 */
missionEnds: boolean,
/**
 * The monthly report of the « Bilan » (ADR-247), sent only to who
 * asked for it and holds `value:read` on the whole company.
 */
monthlyReport: boolean, };

/**
 * Answer of `POST /admin/connectors/{id}/oauth/authorization`: where to
 * send the browser; the attempt goes in a cookie.
 */
export type OAuthAuthorizationStart = { redirectUrl: string, };

/**
 * How the client proves itself to the token endpoint.
 */
export type OAuthClientAuth = "none" | "client_secret_basic" | "client_secret_post";

export type OccurrenceOutcome = "started" | "still_running" | "missed" | "refused" | "failed";

/**
 * Body of `POST /admin/connectors/rest/import`: an OpenAPI 3 description
 * in JSON, as written.
 */
export type OpenApiDescription = { document: string, };

/**
 * A model the operator priced, in USD per million tokens, its cache
 * prices as they apply (given, or from its input price).
 */
export type OperatorModelPrice = { model: string, inputPerMtok: number, outputPerMtok: number, cacheReadPerMtok: number, cacheWritePerMtok: number, };

/**
 * An account as the organisation screen names it.
 */
export type OrgPerson = { id: string, displayName: string, jobTitle: string | null, };

export type OrgUnitRef = { id: string,
/**
 * Its place in the organisation, from the root.
 */
path: string, };

export type OrgUnitType = "company" | "site" | "direction" | "department" | "service" | "team";

/**
 * Body of `PATCH /admin/org-units/{id}`: only the fields sent change.
 */
export type OrgUnitUpdate = { name?: string, type?: OrgUnitType, parentId?: string,
/**
 * `null`: no lead.
 */
leadUserId?: string | null, };

export type OrgUnitView = { id: string, parentId: string | null, name: string, type: OrgUnitType,
/**
 * Organisational lead: informational, it grants no access by itself.
 */
leadUserId: string | null,
/**
 * Accounts whose primary unit it is.
 */
members: Array<string>, };

/**
 * `GET /admin/organization`.
 */
export type Organization = { units: Array<OrgUnitView>, users: Array<OrgPerson>,
/**
 * Changing the tree requires `org:manage` on the whole company.
 */
canManage: boolean, };

/**
 * Where a parameter goes: the path (`{name}`), the query, the JSON body.
 */
export type ParameterLocation = "path" | "query" | "body";

export type ParameterType = "string" | "integer" | "number" | "boolean";

/**
 * Body of `POST /account/password`.
 */
export type PasswordUpdate = { currentPassword: string, newPassword: string, };

/**
 * A permission and its label, to name it wherever a policy or a proposal
 * does, offered or not (ADR-239).
 */
export type PermissionName = { permission: string, label: string, };

export type PermissionView = { permission: string, label: string,
/**
 * `false`: the agent can never exercise it.
 */
delegable: boolean, enforcement: Enforcement, };

/**
 * The person's own authorization of a server: never its tokens.
 */
export type PersonAuthorizationState = { authorizedAt: string,
/**
 * When the access token expires, if it does.
 */
expiresAt: string | null,
/**
 * When its tokens were last renewed, if they were since it was given.
 */
renewedAt: string | null,
/**
 * Whether a refresh token is kept.
 */
renewable: boolean, scopes: Array<string>,
/**
 * Why its last renewal failed, the authorization kept.
 */
renewalFailure: string | null, };

/**
 * A server the person may authorize, or did.
 */
export type PersonAuthorizationView = { connectorId: string, name: string,
/**
 * An authorization may start: the server is enabled, declared for each
 * person, and the person may use the company's connectors. Otherwise
 * their authorization stays theirs to withdraw.
 */
available: boolean,
/**
 * Whether its authorization server must prove that the account they
 * authorize with is their own, any other refused (ADR-175).
 */
verifiesIdentity: boolean, authorization: PersonAuthorizationState | null, };

/**
 * `GET /account/connector-authorizations`.
 */
export type PersonAuthorizations = { servers: Array<PersonAuthorizationView>, };

/**
 * `GET /account/export`: everything exported, as of `exportedAt`.
 */
export type PersonalExport = { exportedAt: string, account: ExportAccount, notifications: NotificationSettings,
/**
 * How the person opens the administration (ADR-231).
 */
interface: InterfaceSettings,
/**
 * The sessions opened in the person's name, still kept (30 days past
 * their end, ADR-185).
 */
sessions: Array<ExportSession>, signIns: Array<ExportSignIn>, secondFactor: ExportSecondFactor, provisioning: Array<ExportProvisioning>,
/**
 * The groups the company's identity provider put the person in
 * (ADR-258).
 */
scimGroups: Array<ExportScimGroup>,
/**
 * The invitation still awaiting the person, if any (ADR-027).
 */
invitation: ExportInvitation | null, conversations: Array<ExportConversation>, memories: Array<ExportMemory>, scheduledTasks: Array<ExportTask>, triggers: Array<ExportTrigger>, missions: Array<ExportMission>, deliverables: Array<ExportDeliverable>,
/**
 * The runs made on the person's behalf, each with the tools it called.
 */
runs: Array<ExportRun>,
/**
 * The validations asked of the person for their own runs.
 */
approvals: Array<ExportApproval>,
/**
 * The decisions the person gave on others' runs: theirs alone.
 */
decisions: Array<ExportDecision>, usage: Array<ExportUsage>,
/**
 * What each request made for the person came to, and their answer on
 * the time it saved them (ADR-245).
 */
requestOutcomes: Array<ExportOutcome>, absences: Array<ExportAbsence>, linkedAccounts: Array<ExportLink>, messagingIdentities: Array<ExportIdentity>, serverAuthorizations: Array<ExportAuthorization>,
/**
 * The account linked at the company's standard mail (ADR-205).
 */
mailAccounts: Array<ExportMailAccount>, };

/**
 * The provider the platform offers every company.
 */
export type PlatformModel = { provider: string, model: string, priced: boolean, };

/**
 * `GET /admin/policies`.
 */
export type Policies = { policies: Array<PolicyView>, permissions: Array<RestrictablePermission>,
/**
 * Domains a policy may restrict as a whole (`domain:*`).
 */
domains: Array<string>, attributes: Array<ConditionAttribute>,
/**
 * The label of every permission of the platform and its connector
 * types: a decided proposal may name one no longer offered.
 */
labels: Array<PermissionName>, };

export type PolicyEffect = "allow" | "deny";

/**
 * An allow policy as proposed: a new one, or the change of `policyId`.
 */
export type PolicyProposalView = { id: string,
/**
 * The allow policy it changes; absent for a new one.
 */
policyId: string | null,
/**
 * The policy as it will stand once approved.
 */
description: string, permissions: Array<string>, condition: Record<string, unknown>, enabled: boolean, proposedBy: ProposalPerson,
/**
 * Proposed by the administrator reading: they may withdraw it, never
 * approve or reject it.
 */
mine: boolean, proposedAt: string,
/**
 * Past it, nobody approves it.
 */
expiresAt: string, status: ProposalStatus,
/**
 * Waiting (pending, not expired), its policy changed since: it can no
 * longer be approved.
 */
outdated: boolean,
/**
 * Absent while pending, or once their account is gone.
 */
decidedBy: ProposalPerson | null, decidedAt: string | null, };

/**
 * `GET /admin/policy-proposals`: every pending proposal, then the latest
 * decided.
 */
export type PolicyProposals = { proposals: Array<PolicyProposalView>, };

/**
 * Body of `PATCH /admin/policies/{id}`: only the fields sent change.
 */
export type PolicyUpdate = { description?: string, permissions?: Array<string>, condition?: Record<string, unknown>, enabled?: boolean, };

export type PolicyView = { id: string, description: string, effect: PolicyEffect, permissions: Array<string>,
/**
 * The condition as stored: `{ all }`, `{ any }`, `{ not }` or a comparison.
 */
condition: Record<string, unknown>, enabled: boolean,
/**
 * A deny policy, written directly (ADR-022). An allow policy is only
 * switched off or deleted directly; any other change of it takes a
 * proposal another administrator approves (ADR-168).
 */
editable: boolean, updatedAt: string, };

/**
 * `GET /admin/processing-register`.
 */
export type ProcessingRegisterView = {
/**
 * The controller: the company's name.
 */
controller: string,
/**
 * Its contact details, if its operator recorded them; else they are
 * first in `to_complete`.
 */
contact: ControllerContactView | null,
/**
 * When it was drawn (RFC 3339): it states the settings of that moment.
 */
drawnAt: string, activities: Array<RegisterActivity>,
/**
 * A general description of the security measures.
 */
measures: Array<string>,
/**
 * What the company, controller, completes itself.
 */
toComplete: Array<string>, };

/**
 * An administrator who proposed or decided.
 */
export type ProposalPerson = { id: string, displayName: string, };

/**
 * Where a proposal stands: a pending one past its expiry is `expired`.
 */
export type ProposalStatus = "pending" | "approved" | "rejected" | "withdrawn" | "expired";

/**
 * A kind of provider a company may choose.
 */
export type ProviderKind = { kind: string, requiresKey: boolean,
/**
 * Served at an endpoint the operator lists.
 */
listedEndpoint: boolean, defaultModel: string | null, };

/**
 * Who chose a recipient.
 */
export type RecipientChoiceView = "company" | "operator";

/**
 * Where a recipient stands, as far as the platform knows.
 */
export type RecipientPlaceView = "europeanUnion" | "outsideEuropeanUnion" | "operatorServer" | "declaredByCompany" | "operator" | "unknown";

/**
 * `POST /account/second-factor/confirmation` and
 * `POST /account/second-factor/recovery-codes`: the recovery codes,
 * shown this once.
 */
export type RecoveryCodes = { codes: Array<string>, };

export type RegisterActivity = {
/**
 * `accounts`, `assistance`, `memory`, `documents`, `connectors`,
 * `gateways`, `audit` or `usage`.
 */
key: string, name: string, purpose: string, subjects: Array<string>, data: Array<string>,
/**
 * What it says of sensitive data, if anything.
 */
sensitive: string | null, recipients: Array<RegisterRecipient>, retention: Array<string>, notes: Array<string>, };

export type RegisterRecipient = { name: string,
/**
 * What it receives the data for.
 */
role: string, place: RecipientPlaceView, placeLabel: string, chosenBy: RecipientChoiceView, chosenByLabel: string, };

export type ReportPeriodView = "current_month" | "previous_month" | "quarter" | "twelve_months";

/**
 * A request of the conversation that came to its end, which the person it
 * served may say saved them time, and their answer.
 */
export type RequestFeedback = { runId: string,
/**
 * The minutes answered (0 for « Non », then 5, 15, 30 and 60 for
 * « 1 h ou plus »); none before they answer.
 */
minutes: number | null, };

/**
 * `POST /auth/password-reset/link`: the account whose password is reset.
 */
export type ResetDetails = { email: string, expiresAt: string, };

/**
 * Body of `POST /auth/password-reset`: the address to send a link to.
 */
export type ResetLinkRequest = { email: string, };

/**
 * `POST /admin/users/{id}/password-link`: the administrator never sees the link.
 */
export type ResetLinkSent = { expiresAt: string, };

/**
 * A REST API as stored, and whether a token is.
 */
export type RestApi = {
/**
 * Its tools are named `rest_<prefix>_<operation>`.
 */
prefix: string, url: string,
/**
 * `null`: the token goes as `Authorization: Bearer`.
 */
tokenHeader: string | null, tokenStored: boolean, operations: Array<RestOperation>, };

/**
 * The operations the description offers, each one a declaration accepts:
 * its paths in the order written, the methods of each in this order: GET,
 * PUT, POST, DELETE, PATCH.
 */
export type RestImport = {
/**
 * `null`: the description gives no complete address.
 */
url: string | null, operations: Array<RestOperation>,
/**
 * What was left aside or changed, and why.
 */
notes: Array<string>, };

/**
 * One operation of the API, which becomes the tool `rest_<prefix>_<name>`.
 */
export type RestOperation = { name: string, title: string,
/**
 * What the model reads of the tool, after the API's prefix.
 */
description: string, method: HttpMethod,
/**
 * Follows the API's address; `{name}` stands for a path parameter.
 */
path: string, parameters: Array<RestParameter>, };

/**
 * What the model may give an operation.
 */
export type RestParameter = { name: string, in: ParameterLocation, type: ParameterType,
/**
 * A path parameter always is.
 */
required?: boolean, description?: string, };

/**
 * A permission a policy may restrict: a business one the platform checks.
 */
export type RestrictablePermission = { permission: string, label: string,
/**
 * Checked resource by resource: a condition on the resource applies.
 */
perResource: boolean, };

/**
 * One kind's duration.
 */
export type RetentionDurationView = { kind: RetentionKindName,
/**
 * What it is, in French.
 */
label: string,
/**
 * What the purge deletes under it, in French (ADR-256).
 */
effect: string, unit: RetentionUnitName,
/**
 * The company's choice, or the platform's without one.
 */
duration: number,
/**
 * What the purge applies now: longer than `duration` while a
 * shortening waits.
 */
inEffect: number,
/**
 * Whether the company chose it.
 */
own: boolean,
/**
 * When a shortening that waits applies; absent when none waits.
 */
shorteningAppliesAt?: string,
/**
 * The platform's duration, which applies without the company's choice.
 */
platform: number,
/**
 * What a company may set: from this much…
 */
min: number,
/**
 * …to this much.
 */
max: number, };

/**
 * What retention purges, by the duration a company sets.
 */
export type RetentionKindName = "conversations" | "episodes" | "departed";

/**
 * The unit of a duration.
 */
export type RetentionUnitName = "months" | "days";

/**
 * Body of `PUT /admin/retention`: every kind's duration, checked against
 * the platform's bounds by the service, which says them in its refusal.
 * One unchanged is left as it is, a shortening that waits with it.
 */
export type RetentionUpdate = { conversationMonths: number, episodeMonths: number, departedDays: number,
/**
 * The `version` the durations were read at: refused once they changed
 * since, what the change was asked on no longer being there.
 */
replaces: string, };

/**
 * `GET /admin/retention`.
 */
export type RetentionView = { durations: Array<RetentionDurationView>,
/**
 * How many days a shortening waits before it applies.
 */
shorteningDelayDays: number,
/**
 * The version of the durations the company set, which a change names
 * (`RetentionUpdate::replaces`, ADR-196).
 */
version: string, };

/**
 * What becomes of a proposed memory: kept as active, or archived.
 */
export type ReviewDecision = "approve" | "reject";

/**
 * Body of `POST /admin/users/{id}/assignments`.
 */
export type RoleGrant = { roleId: string, scope: AssignmentScope,
/**
 * ISO 8601; absent, the role is held until revoked.
 */
expiresAt?: string, };

/**
 * Body of `PATCH /admin/roles/{id}`: only the fields sent change.
 */
export type RoleUpdate = { name?: string, description?: string, permissions?: Array<string>, };

export type RoleView = { id: string, key: string, name: string, description: string,
/**
 * Provided by the platform: neither changed nor deleted.
 */
isSystem: boolean, permissions: Array<string>,
/**
 * Assignments of the role, expired ones and those a group gives
 * included.
 */
assignments: number,
/**
 * The groups of the identity provider that give it (ADR-259): while
 * one does, it is not deleted.
 */
groups: number, heldByYou: boolean, };

/**
 * `GET /admin/roles`.
 */
export type Roles = { roles: Array<RoleView>, catalog: Array<PermissionView>, };

/**
 * The model a run of a kind starts with while the router is on (step 2):
 * the main one, the escalation one, or the one a classification of its
 * request by the main model names.
 */
export type RouterRoute = "main" | "escalation" | "classification";

/**
 * The router's rule for each kind of run.
 */
export type RouterRoutes = {
/**
 * A person's turn of conversation, whatever its channel.
 */
conversation: RouterRoute,
/**
 * A stage of a mission.
 */
mission: RouterRoute,
/**
 * A run a scheduled task started.
 */
scheduledTask: RouterRoute,
/**
 * A run another system started through a hook.
 */
hook: RouterRoute, };

/**
 * The limits a run stops at (`agent_runs.budget`).
 */
export type RunBudget = { maxSteps: number, maxInputTokens: number, maxOutputTokens: number, maxCostMicros: number, maxDurationMs: number, };

/**
 * `GET /runs/{id}`.
 */
export type RunDetail = { run: RunView, tools: Array<ToolInvocation>, approvals: Array<Approval>, events: Array<RunEventRecord>,
/**
 * The sub-agents it handed tasks to, in order (ADR-098).
 */
subRuns: Array<RunListItem>, };

/**
 * An event of a run's journal, as replayed by its event stream.
 */
export type RunEventRecord = { seq: number, type: string, data: unknown, createdAt: string, };

/**
 * The run stopped: ended, or paused for a validation (`awaiting_approval`).
 */
export type RunFinished = { status: RunStatus, error?: string, };

/**
 * `GET /runs`.
 */
export type RunList = { runs: Array<RunListItem>,
/**
 * When older ones were left out, how many are listed at most: the
 * most recent ones (ADR-238).
 */
cutAt: number | null, };

/**
 * A run in the list of the user's runs, or of a run's sub-agents.
 */
export type RunListItem = { id: string, conversationId: string | null, objective: string, agentProfile: AgentProfile, status: RunStatus, usage: RunUsage, error: string | null, createdAt: string, finishedAt: string | null, };

/**
 * The run waits for a worker to execute it (ADR-085): what it does next
 * follows once one claims it.
 */
export type RunQueued = Record<symbol, never>;

/**
 * A run of a conversation, listed with its messages.
 */
export type RunRef = { id: string, status: RunStatus, createdAt: string, };

/**
 * The run was taken up again from its last saved step after a stop of the
 * service (ADR-053).
 */
export type RunResumed = {
/**
 * Read-only actions under way when the service stopped, whose results
 * were lost (tool names).
 */
interrupted: Array<string>, };

export type RunStarted = { objective: string, };

export type RunStatus = "queued" | "running" | "awaiting_approval" | "completed" | "failed" | "cancelled";

/**
 * One event of the stream, by name.
 */
export type RunStreamEvent = { "type": "run_started", "data": RunStarted } | { "type": "connectors_unavailable", "data": ConnectorsUnavailable } | { "type": "assistant_delta", "data": AssistantDelta } | { "type": "assistant_message", "data": AssistantMessage } | { "type": "tool_call", "data": ToolCallEvent } | { "type": "tool_result", "data": ToolResultEvent } | { "type": "approval_requested", "data": ApprovalRequestedEvent } | { "type": "approval_resolved", "data": ApprovalResolvedEvent } | { "type": "verification", "data": VerificationEvent } | { "type": "usage", "data": UsageEvent } | { "type": "run_resumed", "data": RunResumed } | { "type": "run_queued", "data": RunQueued } | { "type": "run_finished", "data": RunFinished };

/**
 * What a run has consumed so far, as the company reads it (ADR-212).
 */
export type RunUsage = { steps: number, toolCalls: number, inputTokens: number, outputTokens: number,
/**
 * What its calls cost the company, in micro-dollars: at the platform's
 * prices on its own key, the amount the operator re-invoices on its
 * key; never what they cost the operator.
 */
costMicros: number, };

export type RunView = { id: string, conversationId: string | null,
/**
 * The run that handed it its task, for a sub-agent's (ADR-098).
 */
parentRunId: string | null, agentProfile: AgentProfile, objective: string, status: RunStatus, autonomyLevel: string, usage: RunUsage, budget: RunBudget, verification: Verification | null, error: string | null, createdAt: string, finishedAt: string | null, };

export type ScheduledTask = { id: string, title: string,
/**
 * Sent as the author's, each time.
 */
instruction: string,
/**
 * ISO days of the week: 1 is Monday.
 */
weekdays: Array<number>,
/**
 * `HH:MM`, in `timeZone`.
 */
time: string, timeZone: string,
/**
 * Paused when `false`.
 */
enabled: boolean, nextRunAt: string | null, lastOccurrence: LastOccurrence | null,
/**
 * Where the last run an occurrence started is, while that conversation
 * exists: an occurrence does not start while that run is under way.
 */
lastConversationId: string | null, };

/**
 * `GET /scheduled-tasks`: the reader's own, oldest first.
 */
export type ScheduledTaskList = { tasks: Array<ScheduledTask>,
/**
 * How many one may keep.
 */
maxTasks: number, };

/**
 * Body of `PATCH /scheduled-tasks/{id}`: what changes; the rest stays.
 */
export type ScheduledTaskUpdate = { title?: string, instruction?: string, weekdays?: Array<number>, time?: string, timeZone?: string, enabled?: boolean, };

export type ScimAuthenticationScheme = { type: string, name: string, description: string, primary: boolean, };

export type ScimBulk = { supported: boolean, maxOperations: number, maxPayloadSize: number, };

export type ScimConfigMeta = { resourceType: string, location: string, };

export type ScimEmail = { value: string, type: string, primary: boolean, };

/**
 * A refusal, as SCIM writes it.
 */
export type ScimErrorBody = { schemas: Array<string>,
/**
 * The HTTP status, as a string.
 */
status: string, scimType?: string, detail: string, };

export type ScimFilterSupport = { supported: boolean, maxResults: number, };

/**
 * A group, as the provider reads it.
 */
export type ScimGroup = { schemas: Array<string>, id: string, externalId?: string, displayName: string,
/**
 * Left out when the provider asked so (`excludedAttributes=members`).
 */
members?: Array<ScimMember>, meta: ScimMeta, };

/**
 * A page of groups (`GET /scim/v2/Groups`).
 */
export type ScimGroupList = { schemas: Array<string>,
/**
 * Every group the request matches, on this page or not.
 */
totalResults: number,
/**
 * The place of the page's first group, from 1.
 */
startIndex: number, itemsPerPage: number, Resources: Array<ScimGroup>, };

/**
 * A member of a group, and the roles it holds through it.
 */
export type ScimGroupMemberView = { id: string, displayName: string, email: string, status: AccountStatus,
/**
 * The group's associations (`GroupRoleView::id`) whose role it holds:
 * one it lacks was left out, the token that put it there could not
 * give it.
 */
roles: Array<string>, };

/**
 * `GET /admin/scim/groups/{id}/members`: the members most recently put in
 * the group, newest first.
 */
export type ScimGroupMembers = { members: Array<ScimGroupMemberView>,
/**
 * When others were left out, how many are listed at most (ADR-238).
 */
cutAt: number | null, };

/**
 * A group, as the identity provider names it, and the roles it gives.
 */
export type ScimGroupView = { id: string, name: string,
/**
 * How many accounts the provider put in it.
 */
members: number, createdAt: string, roles: Array<GroupRoleView>,
/**
 * The reader is one of its members: another administrator sets its
 * roles, as nobody changes their own rights.
 */
includesYou: boolean, };

/**
 * `GET /admin/scim/groups`: the company's most recent groups, newest
 * first.
 */
export type ScimGroups = { groups: Array<ScimGroupView>,
/**
 * When older ones were left out, how many are listed at most: the
 * most recent ones (ADR-238).
 */
cutAt: number | null, };

/**
 * A member of a group: an account of the company.
 */
export type ScimMember = {
/**
 * The account's identifier.
 */
value: string, $ref: string,
/**
 * The account's name.
 */
display: string, };

export type ScimMeta = { resourceType: string, created: string, lastModified: string, location: string, };

/**
 * What this server supports (`GET /scim/v2/ServiceProviderConfig`).
 */
export type ScimServiceProviderConfig = { schemas: Array<string>, patch: ScimSupported, bulk: ScimBulk, filter: ScimFilterSupport, changePassword: ScimSupported, sort: ScimSupported, etag: ScimSupported, authenticationSchemes: Array<ScimAuthenticationScheme>, meta: ScimConfigMeta, };

export type ScimSupported = { supported: boolean, };

/**
 * `GET /admin/scim/tokens`: the company's tokens, where the provider
 * reaches SCIM, and the limits a new token meets.
 */
export type ScimTokens = { tokens: Array<BearerTokenView>,
/**
 * The SCIM base address to give the identity provider.
 */
scimUrl: string,
/**
 * The tokens a company may keep.
 */
maxTokens: number,
/**
 * The longest name a token takes, in characters.
 */
nameLength: number, };

/**
 * An account, as the provider reads it.
 */
export type ScimUser = { schemas: Array<string>, id: string, externalId?: string,
/**
 * The account's address.
 */
userName: string, displayName: string, title?: string, emails: Array<ScimEmail>,
/**
 * Neither disabled nor removed: an account still invited is active.
 */
active: boolean, meta: ScimMeta, };

/**
 * A page of accounts (`GET /scim/v2/Users`).
 */
export type ScimUserList = { schemas: Array<string>,
/**
 * Every account the request matches, on this page or not.
 */
totalResults: number,
/**
 * The place of the page's first account, from 1.
 */
startIndex: number, itemsPerPage: number, Resources: Array<ScimUser>, };

/**
 * Body of the routes that take a code of one's second factor: six digits
 * of the app or a recovery code, checked by the server.
 */
export type SecondFactorCodeInput = { code: string, };

/**
 * `POST /account/second-factor/enrolment`: what the authenticator app is
 * given, shown this once.
 */
export type SecondFactorEnrolment = {
/**
 * The secret in base32, to type by hand.
 */
secret: string,
/**
 * The `otpauth://` address its QR code holds.
 */
uri: string,
/**
 * That QR code, drawn by the server as a `data:image/svg+xml` address
 * (ADR-203).
 */
qrCode: string, };

/**
 * Body of `POST /account/second-factor/enrolment`: the account's password,
 * typed again: a session alone does not change how the account signs in.
 */
export type SecondFactorEnrolmentRequest = { password: string, };

/**
 * Body of `PUT /admin/second-factor`.
 */
export type SecondFactorPolicyUpdate = { requirement: SecondFactorRequirement, };

/**
 * `GET /admin/second-factor`.
 */
export type SecondFactorPolicyView = { requirement: SecondFactorRequirement,
/**
 * The server can keep a secret (`MIMORYA_MASTER_KEY`): without one, no
 * second factor can be required.
 */
secretsAvailable: boolean, };

/**
 * Who must have a second factor to sign in with a password.
 */
export type SecondFactorRequirement = "optional" | "administrators" | "everyone";

/**
 * `GET /account/second-factor`: one's own second factor.
 */
export type SecondFactorStatus = {
/**
 * The account signs in with a password: an account that signs in
 * through its company's identity provider has its second factor there.
 */
applicable: boolean,
/**
 * The server can keep a secret (`MIMORYA_MASTER_KEY`).
 */
available: boolean,
/**
 * The company requires one of this account (ADR-201): it cannot be
 * turned off.
 */
required: boolean, enabled: boolean, enabledAt: string | null,
/**
 * Recovery codes not used yet.
 */
recoveryCodesLeft: number, };

/**
 * Highest sensitivity of the data an account may read.
 */
export type Sensitivity = "public" | "internal" | "confidential" | "restricted";

export type SeriesGranularityView = "day" | "week" | "month";

/**
 * A unit a share may name.
 */
export type ShareableUnit = { id: string, parentId: string | null, name: string, };

/**
 * `POST /auth/login`, `POST /auth/password-reset/complete`,
 * `POST /auth/invitation/accept`: whether the session is open, or waits
 * for the second factor. `GET /auth/second-factor`: what the pending
 * sign-in waits for.
 */
export type SignIn = { next: SignInNext, };

export type SignInNext = "signed_in" | "second_factor" | "second_factor_enrolment";

/**
 * Body of `PUT /admin/skills/{id}/activation`: the version made active.
 */
export type SkillActivation = { version: number,
/**
 * Made active against the regressions its last evaluation found
 * (ADR-104). Absent: not confirmed.
 */
confirmed?: boolean, };

/**
 * `GET /admin/skill-catalog`.
 */
export type SkillCatalog = { packs: Array<CatalogPackView>, };

/**
 * Body of `POST /admin/skill-catalog/additions`: the skill `skill` of the
 * pack `pack`, added to the company, its version active.
 */
export type SkillCatalogAddition = { pack: string, skill: string, };

/**
 * Body of `POST /admin/skill-catalog/updates`: the catalogue's current
 * version of the skill `skill`, added from the pack `pack`, prepared as a
 * draft version of the company's skill (ADR-235).
 */
export type SkillCatalogUpdate = { pack: string, skill: string, };

/**
 * `GET /admin/skills/{id}`: the skill and its versions, the latest first,
 * and its evaluation cases in the order they were written (ADR-103).
 */
export type SkillDetail = { skill: SkillView, versions: Array<SkillVersionView>, cases: Array<SkillEvalCaseView>, };

/**
 * Body of `POST /admin/skills/{id}/cases` and of
 * `PUT /admin/skill-cases/{id}`: the case as a whole.
 */
export type SkillEvalCaseInput = { name: string, request: string,
/**
 * One per line sent, at most `MAX_CRITERIA_LINES`; blank ones are left
 * out, and 1 to 8 must remain, of 300 characters at most
 * (`skill_eval_cases::case_problem`).
 */
criteria: Array<string>, };

export type SkillEvalCaseView = { id: string, name: string,
/**
 * What the case asks, as a person would.
 */
request: string,
/**
 * What a good answer does, one criterion each.
 */
criteria: Array<string>, createdBy: string | null, updatedAt: string, };

/**
 * `GET /admin/skill-evaluations/{id}`.
 */
export type SkillEvaluationDetail = { evaluation: SkillEvaluationView, cases: Array<EvaluatedCaseView>,
/**
 * Whether the answers, issues and tools are shown: to whom the
 * evaluation ran for.
 */
detailsShown: boolean, };

export type SkillEvaluationView = { id: string, version: number,
/**
 * The active version played beside it, when another one was evaluated.
 */
referenceVersion: number | null, status: EvaluationStatus, failure: string | null, cases: number,
/**
 * Cases played so far for the version evaluated.
 */
played: number, passed: number, referencePassed: number | null,
/**
 * Cases the active version passed and the evaluated one did not.
 */
regressions: number, launchedBy: string | null, costMicros: number, createdAt: string, startedAt: string | null, finishedAt: string | null,
/**
 * Played without the connectors that reach outside the platform: the
 * version evaluated was a proposal of the agent no administrator had
 * made active (ADR-153, ADR-156).
 */
insideOnly: boolean, };

/**
 * `GET /admin/skills/{id}/evaluations`: the latest first, and what the
 * company's evaluations cost over thirty days against their limit
 * (ADR-154).
 */
export type SkillEvaluations = { evaluations: Array<SkillEvaluationView>, spentMicros: number,
/**
 * What they may cost over thirty days, as `/admin/evaluation-settings`
 * names it.
 */
maxCostMicros: number, };

/**
 * `GET /admin/skills`.
 */
export type SkillList = { skills: Array<SkillView>, };

/**
 * Body of `POST /admin/skills/{id}/rejection`: the proposal turned down.
 */
export type SkillRejection = { version: number, };

export type SkillStatus = "draft" | "active" | "retired";

/**
 * Body of `PUT /admin/skills/{id}/time-saved`: from 1 to 480 minutes, or
 * none.
 */
export type SkillTimeSaved = { minutesSaved: number | null, };

/**
 * Body of `PATCH /admin/skills/{id}`.
 */
export type SkillUpdate = { description: string, };

/**
 * `POST /admin/skills/{id}/versions`, and `POST /admin/skill-catalog/updates`
 * (ADR-235): the number of the draft version written.
 */
export type SkillVersionCreated = { version: number, };

export type SkillVersionStatus = "draft" | "candidate" | "active" | "rejected" | "retired";

export type SkillVersionView = { version: number, status: SkillVersionStatus,
/**
 * The procedure handed to the agent, in Markdown.
 */
content: string, changelog: string,
/**
 * What an answer that follows it must meet (ADR-106).
 */
qualityCriteria: Array<string>,
/**
 * Whether a run that loads it goes on with the company's escalation
 * model, while its router is on (ADR-207).
 */
modelEscalation: boolean,
/**
 * Proposed by the agent for its author, who validated it (ADR-100).
 */
proposed: boolean,
/**
 * What a proposal of a new skill said the skill covers.
 */
proposedDescription: string | null, createdBy: string | null, createdAt: string,
/**
 * Who made it active last, and when.
 */
approvedBy: string | null, approvedAt: string | null, };

export type SkillView = { id: string, name: string, description: string, status: SkillStatus, activeVersion: number | null, latestVersion: number | null,
/**
 * The agent's proposals awaiting a decision (ADR-100).
 */
proposals: number,
/**
 * The time one use of it is estimated to save, in minutes (ADR-245).
 */
minutesSaved: number | null, updatedAt: string, };

/**
 * `POST /auth/sso/discover`.
 */
export type SsoDiscovery = {
/**
 * Absent: the password only.
 */
provider: SsoProvider | null, };

/**
 * `POST /auth/sso/link`: the company the link signs in to, and its provider.
 */
export type SsoLink = { company: string, provider: SsoProvider,
/**
 * A first sign-in creates the account of a person of its domains.
 */
createsAccounts: boolean, };

/**
 * Body of `POST /auth/sso/link` and `POST /auth/sso/link/start`: the
 * provider the company's sign-in link names.
 */
export type SsoLinkLookup = { provider: string, };

/**
 * Body of `POST /auth/sso/discover` and `POST /auth/sso/start`.
 */
export type SsoLookup = { email: string, };

/**
 * A provider the sign-in page offers.
 */
export type SsoProvider = {
/**
 * `microsoft`, `google` or `oidc`.
 */
kind: string,
/**
 * As the button names it: "Microsoft 365".
 */
name: string,
/**
 * The account signs in through it alone, unless it administers the
 * company's sign-in (ADR-066).
 */
required: boolean, };

/**
 * `POST /auth/sso/start` and `POST /auth/sso/link/start`: where the
 * browser goes to sign in.
 */
export type SsoStart = { redirectUrl: string, };

/**
 * What an account's status may be set to (an invitation is issued, not set).
 */
export type StatusChange = "active" | "disabled";

/**
 * How the company's model is supplied (ADR-208).
 */
export type SupplyFormulaView = "clientKey" | "capped" | "prepaid";

/**
 * Where the company's runs go now.
 */
export type SupplyRunsView = "operatorKey" | "ownProvider" | "none";

/**
 * `POST /account/gateways/{id}/telegram-code`: the bot's link carrying a
 * new code, to open in Telegram, and until when (ADR-133).
 */
export type TelegramLink = { link: string, expiresAt: string, };

/**
 * `POST /admin/users/{id}/password`: shown once, replaced at next sign-in.
 */
export type TemporaryPassword = { temporaryPassword: string, };

/**
 * A tool a server declared, with the policy in force.
 */
export type TestedTool = { name: string, title: string,
/**
 * As the server declares it.
 */
description: string,
/**
 * An administrator's replacement, as written: the model reads it after
 * the server's name (ADR-057).
 */
replacedDescription: string | null, enabled: boolean, risk: ToolRisk, permissions: Array<string>,
/**
 * For an application of the catalogue, the risk its server declares of
 * the tool: proposed, applied only once the administrator saves it
 * (ADR-250).
 */
proposedRisk: ToolRisk | null, };

/**
 * Body of `PUT /runs/{id}/time-saved`: 0, 5, 15, 30 or 60.
 */
export type TimeSavedInput = { minutes: number, };

export type ToolCallEvent = { toolCallId: string, toolName: string, title: string, decision: ToolDecision, reason?: string,
/**
 * The tool's risk when it was called (an unknown tool has none).
 */
risk?: ToolRisk, };

/**
 * As the evaluation's `ToolTrace` stores it.
 */
export type ToolCallView = { name: string, summary: string, isError: boolean, };

/**
 * The policy's decision on a tool call.
 */
export type ToolDecision = "allow" | "require_approval" | "deny";

/**
 * A tool call of a run, with the decision taken on it.
 */
export type ToolInvocation = { id: string, toolName: string, decision: ToolDecision, decisionReason: string | null, status: string, outputSummary: string | null, durationMs: number | null, createdAt: string, };

/**
 * An administrator's policy for one tool, as stored. Every field is
 * optional: absent or `null`, the tool's own declaration applies.
 */
export type ToolPolicy = { enabled?: boolean | null, permissions?: Array<string> | null, risk?: ToolRisk | null, requiresApproval?: boolean | null,
/**
 * What the model reads of the tool, after the server's name, instead of
 * the server's description (ADR-057).
 */
description?: string | null, };

/**
 * One tool's policy as an administrator writes it: absent fields keep the
 * tool's own declaration.
 */
export type ToolPolicyChange = { enabled?: boolean, risk?: ToolRisk, permissions?: Array<string>,
/**
 * Absent or blank: the server's own description (ADR-057).
 */
description?: string, };

export type ToolResultEvent = { toolCallId: string, toolName: string, summary: string, isError: boolean, durationMs: number, };

/**
 * Risk class of a tool, from harmless to irreversible.
 */
export type ToolRisk = "read" | "draft" | "write" | "external" | "irreversible";

/**
 * Tokens (and cost) of one model call.
 */
export type UsageEvent = { inputTokens: number, outputTokens: number,
/**
 * What the call cost the company (ADR-212): its cost on its own key,
 * the amount re-invoiced on the operator's; `null` when the model is
 * not priced.
 */
costMicros: number | null, };

export type UsageKind = "llm" | "embedding";

/**
 * The role of a model call (ADR-207); other uses are the main model's.
 */
export type UsageRole = "main" | "escalation" | "classification" | "advisor" | "review" | "decision";

/**
 * Usage of one model, summed over the period.
 */
export type UsageRow = { provider: string, model: string, kind: UsageKind, role: UsageRole,
/**
 * Made on the operator's key, the platform's model (ADR-208).
 */
onOperatorKey: boolean, calls: number, inputTokens: number, outputTokens: number,
/**
 * What these calls cost the company, in micro-dollars: their estimated
 * cost on its own key, the amount the operator re-invoices on its
 * (ADR-210).
 */
costMicros: number, };

/**
 * `GET /admin/usage`.
 */
export type UsageSummary = {
/**
 * Start of the period.
 */
since: string, rows: Array<UsageRow>,
/**
 * What the company's model escalation spent this month, against its
 * budget, if it chose one (ADR-207).
 */
escalation: EscalationSpending | null,
/**
 * Jev's prices, where the operator opens it or the company asked it
 * (ADR-213).
 */
jevPrices: Array<JevPrice>,
/**
 * The prices the operator gave for the models the platform does not
 * price, in its order (ADR-243).
 */
operatorPrices: Array<OperatorModelPrice>,
/**
 * Whether the reader sets the company's hourly cost: `settings:manage`
 * held on the whole company (ADR-245).
 */
setsHourlyCost: boolean, };

/**
 * `POST /admin/users`.
 */
export type UserCreated = { id: string, invitation: IssuedInvitation, };

/**
 * What a period counts.
 */
export type ValueFigures = {
/**
 * Requests that came to their end.
 */
requests: number,
/**
 * The time they are estimated to have saved, in minutes.
 */
minutesSaved: number,
/**
 * Those minutes at the company's hourly cost, in whole euros; none
 * without an hourly cost, and never in one's own.
 */
valueEuros: number | null,
/**
 * What the model cost, the amount the company pays (ADR-212), in
 * millionths of a dollar.
 */
costMicros: number,
/**
 * That cost for each hour saved; none while no time is estimated.
 */
costPerHourMicros: number | null,
/**
 * Requests whose estimate is the person's answer.
 */
estimatedByAnswer: number,
/**
 * Requests whose estimate is the time of the skill they loaded.
 */
estimatedBySkill: number,
/**
 * Requests that ended without an action refused: the person could say
 * whether they saved time.
 */
answerable: number,
/**
 * Those the person answered on.
 */
answered: number, actionsApproved: number, actionsRefused: number, };

/**
 * One point of the evolution.
 */
export type ValuePoint = {
/**
 * Its first day, `YYYY-MM-DD`.
 */
start: string, requests: number, minutesSaved: number, costMicros: number, };

/**
 * `GET /value-report` and `GET /account/value-report`.
 */
export type ValueReport = { period: ReportPeriodView,
/**
 * The days it covers, `YYYY-MM-DD`, in the platform's time zone.
 */
firstDay: string, lastDay: string,
/**
 * Those of the period it is compared with.
 */
previousFirstDay: string, previousLastDay: string,
/**
 * The company's hourly cost, in whole euros; never in one's own.
 */
hourlyCostEuros: number | null, current: ValueFigures, previous: ValueFigures, granularity: SeriesGranularityView, series: Array<ValuePoint>,
/**
 * The company's units, by name, « Autres » last; none in one's own.
 */
units: Array<ValueUnit> | null,
/**
 * The people a unit needs over the period to be shown apart.
 */
minUnitPeople: number,
/**
 * The skills the requests used most, ten at most; in the company's,
 * only those five people or more had a request handled with over the
 * period.
 */
skills: Array<ValueSkill>, };

/**
 * A skill and the requests it gave their time to.
 */
export type ValueSkill = { name: string, requests: number, minutesSaved: number, };

/**
 * A unit's figures, or those of the units shown with the others.
 */
export type ValueUnit = {
/**
 * None for « Autres ».
 */
id: string | null,
/**
 * None for « Autres »: the units of fewer people, the people without
 * a unit and the units since removed. Its path in the organisation
 * chart when another unit of the company, shown or not, has the same
 * name.
 */
name: string | null,
/**
 * The people a request was handled for there over the period.
 */
people: number, requests: number, minutesSaved: number, };

/**
 * Checks of a run's final answer.
 */
export type Verification = { passed: boolean, issues: Array<string>,
/**
 * True when a model review ran and gave a usable verdict.
 */
judged: boolean, };

/**
 * Checks of a candidate answer; a failed attempt may be followed by another.
 */
export type VerificationEvent = { attempt: number, passed: boolean, issues: Array<string>, };

/**
 * `GET /welcome`.
 */
export type Welcome = {
/**
 * Those of the company's active skills added from the catalogue, in
 * the catalogue's order, `WELCOME_SUGGESTIONS` at most; none when the
 * agent may not read the skills for the person on the web.
 */
suggestions: Array<WelcomeSuggestion>, };

/**
 * A request a skill covers, as a person would make it.
 */
export type WelcomeSuggestion = {
/**
 * The skill's name.
 */
skill: string, text: string, };
