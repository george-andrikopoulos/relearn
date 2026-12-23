resource "google_project_iam_member" "a" {
  role   = "roles/compute.admin"
  member = "user:a@own.example"
  condition {
    title      = "ends"
    expression = "request.time < timestamp('2026-06-01T00:00:00Z')"
  }
}
