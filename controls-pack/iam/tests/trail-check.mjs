// [R:an-iam-change-is-reviewed-as-code] node trail-check.mjs trail.json pipelines.json
// Reads an audit log and reports each change of who may do what that the pipeline did not make: from a console, a
// terminal, or another workload. A person makes this run on a schedule, and an alarm of its exit status.
//   trail.json      CloudTrail { Records: [..] } or its lookup-events answer, Google Cloud audit entries [..], Azure
//                   activity log [..], or Kubernetes audit events [..]
//   pipelines.json  [names]: the role ARN, service account, application id or user name that applies the code. Whole names:
//                   a pattern would let somebody make a role that fits it.
// Prints the event, its time and the kind of actor, and not the actor's name. Exit 0: nothing. 1: a finding.
// 2: a file is missing or empty, or the log holds no event that this reads: a log that is off is not a quiet one.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const WRITES = /^(Accept|Add|Associate|Attach|Change|Create|Deactivate|Delete|Detach|Disable|Disassociate|Enable|Put|Remove|Resync|Set|Update|Upload)/;
/** Grants that live outside IAM: a policy on the thing itself. */
const RESOURCE_POLICY = /^(Put|Delete|Set)(Bucket|Key|Resource|Repository|Queue|Topic|Secret|Access)\w*(Policy|Acl)$|^(Add|Remove)Permission\d*(v2)?$|^(Create|Revoke)Grant$|^PutBucketPublicAccessBlock$|^Modify(Image|Snapshot|DBSnapshot|DBClusterSnapshot)Attribute$|^(Attach|Detach|Create|Update|Delete)Policy$/;
const AWS_SOURCES = /^(iam|sso|sso-directory|identitystore|organizations|rolesanywhere)\.amazonaws\.com$/;
const GCP = /(SetIamPolicy|setIamPolicy|\.(Create|Update|Delete|Undelete|Patch)(Role|ServiceAccount|ServiceAccountKey|WorkloadIdentityPool(Provider)?|Policy))$/;
const AZURE = /^Microsoft\.(Authorization\/(roleAssignments|roleDefinitions|policyAssignments|elevateAccess|locks)|ManagedIdentity\/userAssignedIdentities)\/.*(write|delete|action)$/i;

/** One reader for each log: null for an event it does not know, else { what, when, who, kind, isChange }. */
const READERS = [
  (e) => {
    const r = e.CloudTrailEvent ? JSON.parse(e.CloudTrailEvent) : e;
    if (!r.eventSource || !r.userIdentity) return null;
    const by = r.userIdentity;
    const isWrite = r.readOnly === undefined ? WRITES.test(r.eventName) : r.readOnly !== true && r.readOnly !== 'true';
    return { what: `${r.eventSource.split('.')[0]}:${r.eventName}`, when: r.eventTime, who: [by.sessionContext?.sessionIssuer?.arn ?? by.arn], kind: r.sessionCredentialFromConsole ? 'a console session' : by.type ?? 'unknown',
      // The cloud's own services change their own roles, and a refused attempt changed nothing.
      isChange: by.type !== 'AWSService' && !r.errorCode && ((AWS_SOURCES.test(r.eventSource) && isWrite) || RESOURCE_POLICY.test(r.eventName.replace(/\d{8}(v2)?$/, ''))) };
  },
  (e) => {
    const p = e.protoPayload;
    if (!p?.methodName) return null;
    const who = p.authenticationInfo?.principalEmail;
    return { what: p.methodName, when: e.timestamp, who: [who], kind: /gserviceaccount\.com$/.test(who ?? '') ? 'a service account' : 'a person', isChange: GCP.test(p.methodName) && !p.status?.code };
  },
  (e) => {
    const name = e.operationName?.value ?? (typeof e.operationName === 'string' ? e.operationName : undefined);
    if (!name || !(e.caller || e.claims || e.identity)) return null;
    return { what: name, when: e.eventTimestamp ?? e.time, who: [e.caller, e.claims?.appid], kind: /@/.test(e.caller ?? '') ? 'a person' : 'an application', isChange: AZURE.test(name) && !/^(Failed|Started|Failure)$/i.test(e.status?.value ?? e.resultType ?? '') };
  },
  (e) => {
    if (!e.verb || !e.objectRef || !e.user) return null;
    return { what: `${e.verb} ${e.objectRef.resource}`, when: e.requestReceivedTimestamp, who: [e.user.username], kind: /^system:serviceaccount:/.test(e.user.username) ? 'a service account' : 'a user',
      isChange: e.objectRef.apiGroup === 'rbac.authorization.k8s.io' && /^(create|update|patch|delete|deletecollection)$/.test(e.verb) && (e.responseStatus?.code ?? 200) < 300 && !/^system:(apiserver|kube-controller-manager|node:)/.test(e.user.username) };
  },
];

/** The findings, and how many events could be read. */
export function review(trail, pipelines) {
  const events = Array.isArray(trail) ? trail : trail?.Records ?? trail?.Events ?? trail?.items ?? trail?.value ?? [];
  const read = events.map((e) => READERS.reduce((got, r) => got ?? r(e), null)).filter((e) => e !== null);
  const found = read.filter((e) => e.isChange && !e.who.some((w) => w !== undefined && pipelines.includes(w)))
    .map((e) => ({ tag: 'an-iam-change-is-reviewed-as-code', what: `${e.what} at ${e.when} by ${e.kind}, and not by the pipeline` }));
  return { found, read: read.length };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  let trail; let pipelines;
  try { [trail, pipelines] = process.argv.slice(2, 4).map((f) => JSON.parse(readFileSync(f, 'utf8'))); } catch { /* said below */ }
  if (!Array.isArray(pipelines) || pipelines.length === 0 || pipelines.some((p) => typeof p !== 'string' || p.includes('*'))) { console.error('trail-check: name the pipelines, whole and without *'); process.exit(2); }
  const { found, read } = review(trail, pipelines);
  if (read === 0) { console.error('trail-check: no event in this log can be read'); process.exit(2); }
  for (const f of found) console.log(`FOUND ${f.tag}: ${f.what}`);
  console.log(`${read} events read, ${found.length} changes outside the pipeline`);
  process.exit(found.length > 0 ? 1 : 0);
}
