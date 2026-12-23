resource "google_project_iam_member" "a" {
  role   = "roles/compute.admin"
  member = "user:a@own.example"
}
