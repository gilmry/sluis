# Lues par ../../archipel.sh.

output "adresse" {
  description = "Adresse IPv4 publique de l'île."
  value = one([
    for a in flatten([for n in try(ovh_cloud_instance.ile.current_state.networks, []) : n.addresses]) : a.ip if a.version == 4
  ])
}

output "jetable" {
  description = "L'île peut-elle être détruite par le lanceur."
  value       = var.jetable
}

output "moteur" {
  description = "docker ou k3s, lu par Ansible."
  value       = var.moteur
}
