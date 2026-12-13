# generated from rosidl_cmake/cmake/rosidl_cmake_aggregate_target-extras.cmake.in

# Create a convenience aggregate target rmoss_interfaces::rmoss_interfaces
# that links all generated interface targets, so downstream packages can use
# a single modern CMake target name instead of ${rmoss_interfaces_TARGETS}.
if(rmoss_interfaces_TARGETS AND NOT TARGET rmoss_interfaces::rmoss_interfaces)
  add_library(rmoss_interfaces::rmoss_interfaces INTERFACE IMPORTED)
  set_target_properties(rmoss_interfaces::rmoss_interfaces PROPERTIES
    INTERFACE_LINK_LIBRARIES "${rmoss_interfaces_TARGETS}")
endif()
