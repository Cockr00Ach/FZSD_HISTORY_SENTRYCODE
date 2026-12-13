// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from fzsd_rm_interfaces:msg/Models.idl
// generated code does not contain a copyright notice
#include "fzsd_rm_interfaces/msg/detail/models__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `chassis`
// Member `gimbal`
// Member `shoot`
// Member `arm`
// Member `custom_controller`
#include "rosidl_runtime_c/string_functions.h"

bool
fzsd_rm_interfaces__msg__Models__init(fzsd_rm_interfaces__msg__Models * msg)
{
  if (!msg) {
    return false;
  }
  // chassis
  if (!rosidl_runtime_c__String__init(&msg->chassis)) {
    fzsd_rm_interfaces__msg__Models__fini(msg);
    return false;
  }
  // gimbal
  if (!rosidl_runtime_c__String__init(&msg->gimbal)) {
    fzsd_rm_interfaces__msg__Models__fini(msg);
    return false;
  }
  // shoot
  if (!rosidl_runtime_c__String__init(&msg->shoot)) {
    fzsd_rm_interfaces__msg__Models__fini(msg);
    return false;
  }
  // arm
  if (!rosidl_runtime_c__String__init(&msg->arm)) {
    fzsd_rm_interfaces__msg__Models__fini(msg);
    return false;
  }
  // custom_controller
  if (!rosidl_runtime_c__String__init(&msg->custom_controller)) {
    fzsd_rm_interfaces__msg__Models__fini(msg);
    return false;
  }
  return true;
}

void
fzsd_rm_interfaces__msg__Models__fini(fzsd_rm_interfaces__msg__Models * msg)
{
  if (!msg) {
    return;
  }
  // chassis
  rosidl_runtime_c__String__fini(&msg->chassis);
  // gimbal
  rosidl_runtime_c__String__fini(&msg->gimbal);
  // shoot
  rosidl_runtime_c__String__fini(&msg->shoot);
  // arm
  rosidl_runtime_c__String__fini(&msg->arm);
  // custom_controller
  rosidl_runtime_c__String__fini(&msg->custom_controller);
}

bool
fzsd_rm_interfaces__msg__Models__are_equal(const fzsd_rm_interfaces__msg__Models * lhs, const fzsd_rm_interfaces__msg__Models * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // chassis
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->chassis), &(rhs->chassis)))
  {
    return false;
  }
  // gimbal
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->gimbal), &(rhs->gimbal)))
  {
    return false;
  }
  // shoot
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->shoot), &(rhs->shoot)))
  {
    return false;
  }
  // arm
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->arm), &(rhs->arm)))
  {
    return false;
  }
  // custom_controller
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->custom_controller), &(rhs->custom_controller)))
  {
    return false;
  }
  return true;
}

bool
fzsd_rm_interfaces__msg__Models__copy(
  const fzsd_rm_interfaces__msg__Models * input,
  fzsd_rm_interfaces__msg__Models * output)
{
  if (!input || !output) {
    return false;
  }
  // chassis
  if (!rosidl_runtime_c__String__copy(
      &(input->chassis), &(output->chassis)))
  {
    return false;
  }
  // gimbal
  if (!rosidl_runtime_c__String__copy(
      &(input->gimbal), &(output->gimbal)))
  {
    return false;
  }
  // shoot
  if (!rosidl_runtime_c__String__copy(
      &(input->shoot), &(output->shoot)))
  {
    return false;
  }
  // arm
  if (!rosidl_runtime_c__String__copy(
      &(input->arm), &(output->arm)))
  {
    return false;
  }
  // custom_controller
  if (!rosidl_runtime_c__String__copy(
      &(input->custom_controller), &(output->custom_controller)))
  {
    return false;
  }
  return true;
}

fzsd_rm_interfaces__msg__Models *
fzsd_rm_interfaces__msg__Models__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  fzsd_rm_interfaces__msg__Models * msg = (fzsd_rm_interfaces__msg__Models *)allocator.allocate(sizeof(fzsd_rm_interfaces__msg__Models), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(fzsd_rm_interfaces__msg__Models));
  bool success = fzsd_rm_interfaces__msg__Models__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
fzsd_rm_interfaces__msg__Models__destroy(fzsd_rm_interfaces__msg__Models * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    fzsd_rm_interfaces__msg__Models__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
fzsd_rm_interfaces__msg__Models__Sequence__init(fzsd_rm_interfaces__msg__Models__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  fzsd_rm_interfaces__msg__Models * data = NULL;

  if (size) {
    data = (fzsd_rm_interfaces__msg__Models *)allocator.zero_allocate(size, sizeof(fzsd_rm_interfaces__msg__Models), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = fzsd_rm_interfaces__msg__Models__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        fzsd_rm_interfaces__msg__Models__fini(&data[i - 1]);
      }
      allocator.deallocate(data, allocator.state);
      return false;
    }
  }
  array->data = data;
  array->size = size;
  array->capacity = size;
  return true;
}

void
fzsd_rm_interfaces__msg__Models__Sequence__fini(fzsd_rm_interfaces__msg__Models__Sequence * array)
{
  if (!array) {
    return;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();

  if (array->data) {
    // ensure that data and capacity values are consistent
    assert(array->capacity > 0);
    // finalize all array elements
    for (size_t i = 0; i < array->capacity; ++i) {
      fzsd_rm_interfaces__msg__Models__fini(&array->data[i]);
    }
    allocator.deallocate(array->data, allocator.state);
    array->data = NULL;
    array->size = 0;
    array->capacity = 0;
  } else {
    // ensure that data, size, and capacity values are consistent
    assert(0 == array->size);
    assert(0 == array->capacity);
  }
}

fzsd_rm_interfaces__msg__Models__Sequence *
fzsd_rm_interfaces__msg__Models__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  fzsd_rm_interfaces__msg__Models__Sequence * array = (fzsd_rm_interfaces__msg__Models__Sequence *)allocator.allocate(sizeof(fzsd_rm_interfaces__msg__Models__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = fzsd_rm_interfaces__msg__Models__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
fzsd_rm_interfaces__msg__Models__Sequence__destroy(fzsd_rm_interfaces__msg__Models__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    fzsd_rm_interfaces__msg__Models__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
fzsd_rm_interfaces__msg__Models__Sequence__are_equal(const fzsd_rm_interfaces__msg__Models__Sequence * lhs, const fzsd_rm_interfaces__msg__Models__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!fzsd_rm_interfaces__msg__Models__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
fzsd_rm_interfaces__msg__Models__Sequence__copy(
  const fzsd_rm_interfaces__msg__Models__Sequence * input,
  fzsd_rm_interfaces__msg__Models__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(fzsd_rm_interfaces__msg__Models);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    fzsd_rm_interfaces__msg__Models * data =
      (fzsd_rm_interfaces__msg__Models *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!fzsd_rm_interfaces__msg__Models__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          fzsd_rm_interfaces__msg__Models__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!fzsd_rm_interfaces__msg__Models__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
