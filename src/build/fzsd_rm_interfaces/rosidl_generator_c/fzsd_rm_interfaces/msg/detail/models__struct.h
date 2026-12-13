// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from fzsd_rm_interfaces:msg/Models.idl
// generated code does not contain a copyright notice

#ifndef FZSD_RM_INTERFACES__MSG__DETAIL__MODELS__STRUCT_H_
#define FZSD_RM_INTERFACES__MSG__DETAIL__MODELS__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'chassis'
// Member 'gimbal'
// Member 'shoot'
// Member 'arm'
// Member 'custom_controller'
#include "rosidl_runtime_c/string.h"

/// Struct defined in msg/Models in the package fzsd_rm_interfaces.
typedef struct fzsd_rm_interfaces__msg__Models
{
  rosidl_runtime_c__String chassis;
  rosidl_runtime_c__String gimbal;
  rosidl_runtime_c__String shoot;
  rosidl_runtime_c__String arm;
  rosidl_runtime_c__String custom_controller;
} fzsd_rm_interfaces__msg__Models;

// Struct for a sequence of fzsd_rm_interfaces__msg__Models.
typedef struct fzsd_rm_interfaces__msg__Models__Sequence
{
  fzsd_rm_interfaces__msg__Models * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} fzsd_rm_interfaces__msg__Models__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // FZSD_RM_INTERFACES__MSG__DETAIL__MODELS__STRUCT_H_
