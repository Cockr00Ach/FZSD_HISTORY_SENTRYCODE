// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from fzsd_rm_interfaces:msg/EventData.idl
// generated code does not contain a copyright notice
#include "fzsd_rm_interfaces/msg/detail/event_data__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


bool
fzsd_rm_interfaces__msg__EventData__init(fzsd_rm_interfaces__msg__EventData * msg)
{
  if (!msg) {
    return false;
  }
  // supply_station_front
  // supply_station_internal
  // supply_zone
  // center_gain_zone
  // small_energy
  // big_energy
  // circular_highland
  // trapezoidal_highland_3
  // trapezoidal_highland_4
  // base_virtual_shield_remaining
  return true;
}

void
fzsd_rm_interfaces__msg__EventData__fini(fzsd_rm_interfaces__msg__EventData * msg)
{
  if (!msg) {
    return;
  }
  // supply_station_front
  // supply_station_internal
  // supply_zone
  // center_gain_zone
  // small_energy
  // big_energy
  // circular_highland
  // trapezoidal_highland_3
  // trapezoidal_highland_4
  // base_virtual_shield_remaining
}

bool
fzsd_rm_interfaces__msg__EventData__are_equal(const fzsd_rm_interfaces__msg__EventData * lhs, const fzsd_rm_interfaces__msg__EventData * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // supply_station_front
  if (lhs->supply_station_front != rhs->supply_station_front) {
    return false;
  }
  // supply_station_internal
  if (lhs->supply_station_internal != rhs->supply_station_internal) {
    return false;
  }
  // supply_zone
  if (lhs->supply_zone != rhs->supply_zone) {
    return false;
  }
  // center_gain_zone
  if (lhs->center_gain_zone != rhs->center_gain_zone) {
    return false;
  }
  // small_energy
  if (lhs->small_energy != rhs->small_energy) {
    return false;
  }
  // big_energy
  if (lhs->big_energy != rhs->big_energy) {
    return false;
  }
  // circular_highland
  if (lhs->circular_highland != rhs->circular_highland) {
    return false;
  }
  // trapezoidal_highland_3
  if (lhs->trapezoidal_highland_3 != rhs->trapezoidal_highland_3) {
    return false;
  }
  // trapezoidal_highland_4
  if (lhs->trapezoidal_highland_4 != rhs->trapezoidal_highland_4) {
    return false;
  }
  // base_virtual_shield_remaining
  if (lhs->base_virtual_shield_remaining != rhs->base_virtual_shield_remaining) {
    return false;
  }
  return true;
}

bool
fzsd_rm_interfaces__msg__EventData__copy(
  const fzsd_rm_interfaces__msg__EventData * input,
  fzsd_rm_interfaces__msg__EventData * output)
{
  if (!input || !output) {
    return false;
  }
  // supply_station_front
  output->supply_station_front = input->supply_station_front;
  // supply_station_internal
  output->supply_station_internal = input->supply_station_internal;
  // supply_zone
  output->supply_zone = input->supply_zone;
  // center_gain_zone
  output->center_gain_zone = input->center_gain_zone;
  // small_energy
  output->small_energy = input->small_energy;
  // big_energy
  output->big_energy = input->big_energy;
  // circular_highland
  output->circular_highland = input->circular_highland;
  // trapezoidal_highland_3
  output->trapezoidal_highland_3 = input->trapezoidal_highland_3;
  // trapezoidal_highland_4
  output->trapezoidal_highland_4 = input->trapezoidal_highland_4;
  // base_virtual_shield_remaining
  output->base_virtual_shield_remaining = input->base_virtual_shield_remaining;
  return true;
}

fzsd_rm_interfaces__msg__EventData *
fzsd_rm_interfaces__msg__EventData__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  fzsd_rm_interfaces__msg__EventData * msg = (fzsd_rm_interfaces__msg__EventData *)allocator.allocate(sizeof(fzsd_rm_interfaces__msg__EventData), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(fzsd_rm_interfaces__msg__EventData));
  bool success = fzsd_rm_interfaces__msg__EventData__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
fzsd_rm_interfaces__msg__EventData__destroy(fzsd_rm_interfaces__msg__EventData * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    fzsd_rm_interfaces__msg__EventData__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
fzsd_rm_interfaces__msg__EventData__Sequence__init(fzsd_rm_interfaces__msg__EventData__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  fzsd_rm_interfaces__msg__EventData * data = NULL;

  if (size) {
    data = (fzsd_rm_interfaces__msg__EventData *)allocator.zero_allocate(size, sizeof(fzsd_rm_interfaces__msg__EventData), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = fzsd_rm_interfaces__msg__EventData__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        fzsd_rm_interfaces__msg__EventData__fini(&data[i - 1]);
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
fzsd_rm_interfaces__msg__EventData__Sequence__fini(fzsd_rm_interfaces__msg__EventData__Sequence * array)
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
      fzsd_rm_interfaces__msg__EventData__fini(&array->data[i]);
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

fzsd_rm_interfaces__msg__EventData__Sequence *
fzsd_rm_interfaces__msg__EventData__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  fzsd_rm_interfaces__msg__EventData__Sequence * array = (fzsd_rm_interfaces__msg__EventData__Sequence *)allocator.allocate(sizeof(fzsd_rm_interfaces__msg__EventData__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = fzsd_rm_interfaces__msg__EventData__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
fzsd_rm_interfaces__msg__EventData__Sequence__destroy(fzsd_rm_interfaces__msg__EventData__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    fzsd_rm_interfaces__msg__EventData__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
fzsd_rm_interfaces__msg__EventData__Sequence__are_equal(const fzsd_rm_interfaces__msg__EventData__Sequence * lhs, const fzsd_rm_interfaces__msg__EventData__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!fzsd_rm_interfaces__msg__EventData__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
fzsd_rm_interfaces__msg__EventData__Sequence__copy(
  const fzsd_rm_interfaces__msg__EventData__Sequence * input,
  fzsd_rm_interfaces__msg__EventData__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(fzsd_rm_interfaces__msg__EventData);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    fzsd_rm_interfaces__msg__EventData * data =
      (fzsd_rm_interfaces__msg__EventData *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!fzsd_rm_interfaces__msg__EventData__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          fzsd_rm_interfaces__msg__EventData__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!fzsd_rm_interfaces__msg__EventData__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
